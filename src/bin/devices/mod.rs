use adaptive_copy_engine::strategy::{DeviceEndpoint, StorageKind};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

// The Win32 descriptor parser is only needed by the Windows storage probe;
// unit tests keep it available on non-Windows hosts for deterministic checks.
#[cfg(any(windows, test))]
fn parse_seek_penalty_descriptor(bytes: &[u8]) -> Option<bool> {
    bytes.get(8).map(|value| *value != 0)
}

/// Detects the physical storage behind an existing path. Unknown is returned
/// whenever Windows cannot prove the mapping; ACE never guesses topology.
pub fn detect_endpoint(path: &Path) -> DeviceEndpoint {
    #[cfg(windows)]
    {
        windows::detect_endpoint(path)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        DeviceEndpoint::default()
    }
}

/// Combines all selected source roots. The result is only considered known
/// when every source endpoint is identifiable and has the same storage class.
pub fn detect_sources(paths: &[PathBuf]) -> DeviceEndpoint {
    let mut ids = BTreeSet::new();
    let mut kind = None;
    for path in paths {
        let endpoint = detect_endpoint(path);
        if endpoint.kind == StorageKind::Network {
            return DeviceEndpoint {
                kind: StorageKind::Network,
                physical_id: String::new(),
            };
        }
        if endpoint.kind == StorageKind::Unknown || endpoint.physical_id.is_empty() {
            return DeviceEndpoint::default();
        }
        if kind.is_some_and(|known| known != endpoint.kind) {
            return DeviceEndpoint::default();
        }
        kind = Some(endpoint.kind);
        ids.extend(
            endpoint
                .physical_id
                .split(',')
                .filter(|id| !id.is_empty())
                .map(str::to_owned),
        );
    }
    if ids.is_empty() {
        return DeviceEndpoint::default();
    }
    DeviceEndpoint {
        kind: kind.unwrap_or(StorageKind::Unknown),
        physical_id: ids.into_iter().collect::<Vec<_>>().join(","),
    }
}

#[cfg(windows)]
mod windows {
    use super::*;
    use std::ffi::{OsStr, c_void};
    use std::os::windows::ffi::OsStrExt;

    const FILE_SHARE_READ: u32 = 0x0000_0001;
    const FILE_SHARE_WRITE: u32 = 0x0000_0002;
    const OPEN_EXISTING: u32 = 3;
    const DRIVE_REMOTE: u32 = 4;
    const IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS: u32 = 0x0056_0000;
    const IOCTL_STORAGE_QUERY_PROPERTY: u32 = 0x002D_1400;
    const INVALID_HANDLE_VALUE: isize = -1;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct StoragePropertyQuery {
        property_id: u32,
        query_type: u32,
        additional_parameters: [u8; 1],
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct StorageDeviceDescriptor {
        version: u32,
        size: u32,
        device_type: u8,
        device_type_modifier: u8,
        removable_media: u8,
        command_queueing: u8,
        vendor_id_offset: u32,
        product_id_offset: u32,
        product_revision_offset: u32,
        serial_number_offset: u32,
        bus_type: u32,
        raw_properties_length: u32,
    }

    #[repr(C)]
    struct OwnedHandle(*mut c_void);

    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 as isize != INVALID_HANDLE_VALUE {
                // SAFETY: this wrapper owns the handle returned by CreateFileW.
                unsafe { CloseHandle(self.0) };
            }
        }
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetVolumePathNameW(
            file_name: *const u16,
            volume_path_name: *mut u16,
            buffer_length: u32,
        ) -> i32;
        fn GetDriveTypeW(root_path_name: *const u16) -> u32;
        fn GetVolumeNameForVolumeMountPointW(
            volume_mount_point: *const u16,
            volume_name: *mut u16,
            buffer_length: u32,
        ) -> i32;
        fn CreateFileW(
            file_name: *const u16,
            desired_access: u32,
            share_mode: u32,
            security_attributes: *mut c_void,
            creation_disposition: u32,
            flags_and_attributes: u32,
            template_file: *mut c_void,
        ) -> *mut c_void;
        fn DeviceIoControl(
            device: *mut c_void,
            control_code: u32,
            input_buffer: *mut c_void,
            input_buffer_size: u32,
            output_buffer: *mut c_void,
            output_buffer_size: u32,
            bytes_returned: *mut u32,
            overlapped: *mut c_void,
        ) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    fn wide_z(value: &OsStr) -> Vec<u16> {
        value.encode_wide().chain(std::iter::once(0)).collect()
    }

    fn open_device(path: &str) -> Option<OwnedHandle> {
        let wide = wide_z(OsStr::new(path));
        // SAFETY: wide is NUL-terminated and remains alive for the call.
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        if handle.is_null() || handle as isize == INVALID_HANDLE_VALUE {
            None
        } else {
            Some(OwnedHandle(handle))
        }
    }

    pub(super) fn volume_device_path(volume_root: &str) -> Option<String> {
        let trimmed = volume_root.trim_end_matches(['\\', '/']);
        if trimmed.as_bytes().get(1) == Some(&b':') {
            return Some(format!(r"\\.\{trimmed}"));
        }
        let guid = trimmed.strip_prefix(r"\\?\")?;
        if guid.starts_with("Volume{") {
            return Some(format!(r"\\?\{guid}"));
        }
        None
    }

    fn volume_disk_numbers(volume: &str) -> Option<Vec<u32>> {
        let handle = open_device(volume)?;
        let mut output = [0u64; 512];
        let mut bytes_returned = 0u32;
        // SAFETY: the handle is valid, output is writable/aligned, and no input
        // buffer is required by IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS.
        let ok = unsafe {
            DeviceIoControl(
                handle.0,
                IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS,
                std::ptr::null_mut(),
                0,
                output.as_mut_ptr().cast(),
                std::mem::size_of_val(&output) as u32,
                &mut bytes_returned,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 || bytes_returned < 8 {
            return None;
        }

        let bytes = output.as_ptr().cast::<u8>();
        // VOLUME_DISK_EXTENTS starts with a 4-byte count and an alignment
        // padding word, followed by 24-byte DISK_EXTENT records on x64.
        // SAFETY: the first 4 bytes are present according to bytes_returned.
        let count = unsafe { std::ptr::read_unaligned(bytes.cast::<u32>()) } as usize;
        let available = (bytes_returned as usize - 8) / 24;
        if count == 0 || count > available || count > 128 {
            return None;
        }
        let mut numbers = BTreeSet::new();
        for index in 0..count {
            let offset = 8 + index * 24;
            // SAFETY: bounds above guarantee the disk number is inside the
            // returned extent records.
            let number = unsafe { std::ptr::read_unaligned(bytes.add(offset).cast::<u32>()) };
            numbers.insert(number);
        }
        Some(numbers.into_iter().collect())
    }

    fn query_storage_kind(disk_number: u32) -> StorageKind {
        let Some(handle) = open_device(&format!(r"\\.\PhysicalDrive{disk_number}")) else {
            return StorageKind::Unknown;
        };

        let mut query = StoragePropertyQuery {
            property_id: 0,
            query_type: 0,
            additional_parameters: [0],
        };
        let mut descriptor_buffer = [0u64; 64];
        let mut bytes_returned = 0u32;
        // SAFETY: query and output are valid, properly aligned buffers.
        let descriptor_ok = unsafe {
            DeviceIoControl(
                handle.0,
                IOCTL_STORAGE_QUERY_PROPERTY,
                (&mut query as *mut StoragePropertyQuery).cast(),
                std::mem::size_of::<StoragePropertyQuery>() as u32,
                descriptor_buffer.as_mut_ptr().cast(),
                std::mem::size_of_val(&descriptor_buffer) as u32,
                &mut bytes_returned,
                std::ptr::null_mut(),
            )
        };
        if descriptor_ok == 0
            || bytes_returned < std::mem::size_of::<StorageDeviceDescriptor>() as u32
        {
            return StorageKind::Unknown;
        }
        // SAFETY: the size check above guarantees the complete descriptor exists.
        let descriptor = unsafe {
            std::ptr::read_unaligned(descriptor_buffer.as_ptr().cast::<StorageDeviceDescriptor>())
        };

        const BUS_TYPE_USB: u32 = 7;
        const BUS_TYPE_SD: u32 = 12;
        const BUS_TYPE_MMC: u32 = 13;
        const BUS_TYPE_NVME: u32 = 17;
        if descriptor.bus_type == BUS_TYPE_NVME {
            return StorageKind::NvmeSsd;
        }
        if descriptor.removable_media != 0
            && matches!(
                descriptor.bus_type,
                BUS_TYPE_USB | BUS_TYPE_SD | BUS_TYPE_MMC
            )
        {
            return StorageKind::RemovableFlash;
        }

        // StorageDeviceSeekPenaltyProperty. Zero means no seek penalty (SSD);
        // nonzero means rotational media.
        query.property_id = 7;
        let mut seek_buffer = [0u64; 4];
        bytes_returned = 0;
        // SAFETY: the same query structure is valid with property id 7; output
        // is an aligned bounded buffer.
        let seek_ok = unsafe {
            DeviceIoControl(
                handle.0,
                IOCTL_STORAGE_QUERY_PROPERTY,
                (&mut query as *mut StoragePropertyQuery).cast(),
                std::mem::size_of::<StoragePropertyQuery>() as u32,
                seek_buffer.as_mut_ptr().cast(),
                std::mem::size_of_val(&seek_buffer) as u32,
                &mut bytes_returned,
                std::ptr::null_mut(),
            )
        };
        let buffer_len = std::mem::size_of_val(&seek_buffer);
        if seek_ok == 0 || bytes_returned < 9 || bytes_returned as usize > buffer_len {
            return StorageKind::Unknown;
        }
        // DEVICE_SEEK_PENALTY_DESCRIPTOR is { DWORD Version, DWORD Size,
        // BOOLEAN IncursSeekPenalty }; the flag is byte 8, not byte 4.
        // SAFETY: bytes_returned is checked against the fixed output buffer.
        let returned = unsafe {
            std::slice::from_raw_parts(seek_buffer.as_ptr().cast::<u8>(), bytes_returned as usize)
        };
        let Some(incurs_seek_penalty) = parse_seek_penalty_descriptor(returned) else {
            return StorageKind::Unknown;
        };
        if !incurs_seek_penalty {
            StorageKind::SataSsd
        } else {
            StorageKind::Hdd
        }
    }

    pub fn detect_endpoint(path: &Path) -> DeviceEndpoint {
        let display = path.to_string_lossy();
        if display.starts_with(r"\\") || display.starts_with("//") {
            return DeviceEndpoint {
                kind: StorageKind::Network,
                physical_id: String::new(),
            };
        }

        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let file_name = wide_z(canonical.as_os_str());
        let mut volume_root = vec![0u16; 32_768];
        // SAFETY: both UTF-16 buffers are valid and output capacity is passed.
        let ok = unsafe {
            GetVolumePathNameW(
                file_name.as_ptr(),
                volume_root.as_mut_ptr(),
                volume_root.len() as u32,
            )
        };
        if ok == 0 {
            return DeviceEndpoint::default();
        }
        // SAFETY: volume_root is NUL-terminated by GetVolumePathNameW on success.
        if unsafe { GetDriveTypeW(volume_root.as_ptr()) } == DRIVE_REMOTE {
            return DeviceEndpoint {
                kind: StorageKind::Network,
                physical_id: String::new(),
            };
        }
        let mut volume_name = vec![0u16; 128];
        // Resolve mount-point paths (including mounted folders) to the actual
        // volume GUID before asking Windows for the physical disk extents.
        // SAFETY: volume_root is NUL-terminated and volume_name is a writable buffer.
        let volume_name_ok = unsafe {
            GetVolumeNameForVolumeMountPointW(
                volume_root.as_ptr(),
                volume_name.as_mut_ptr(),
                volume_name.len() as u32,
            )
        };
        if volume_name_ok == 0 {
            return DeviceEndpoint::default();
        }
        let volume_name_end = volume_name
            .iter()
            .position(|unit| *unit == 0)
            .unwrap_or(volume_name.len());
        let volume_name = String::from_utf16_lossy(&volume_name[..volume_name_end]);
        let Some(volume_device) = volume_device_path(&volume_name) else {
            return DeviceEndpoint::default();
        };
        let Some(numbers) = volume_disk_numbers(&volume_device) else {
            return DeviceEndpoint::default();
        };

        let kinds = numbers
            .iter()
            .map(|number| query_storage_kind(*number))
            .collect::<Vec<_>>();
        let Some(first_kind) = kinds.first().copied() else {
            return DeviceEndpoint::default();
        };
        let kind =
            if first_kind != StorageKind::Unknown && kinds.iter().all(|kind| *kind == first_kind) {
                first_kind
            } else {
                StorageKind::Unknown
            };
        let physical_id = numbers
            .iter()
            .map(|number| format!("disk:{number}"))
            .collect::<Vec<_>>()
            .join(",");
        DeviceEndpoint { kind, physical_id }
    }
}

#[cfg(test)]
mod seek_penalty_descriptor_tests {
    use super::parse_seek_penalty_descriptor;

    #[test]
    fn seek_penalty_flag_is_read_after_both_dword_header_fields() {
        let mut descriptor = [0u8; 9];
        descriptor[0..4].copy_from_slice(&12u32.to_le_bytes());
        descriptor[4..8].copy_from_slice(&9u32.to_le_bytes());
        descriptor[8] = 0;
        assert_eq!(parse_seek_penalty_descriptor(&descriptor), Some(false));

        descriptor[8] = 1;
        assert_eq!(parse_seek_penalty_descriptor(&descriptor), Some(true));
    }

    #[test]
    fn incomplete_seek_penalty_descriptor_is_unknown() {
        let mut descriptor = [0u8; 8];
        descriptor[4..8].copy_from_slice(&9u32.to_le_bytes());
        assert_eq!(parse_seek_penalty_descriptor(&descriptor), None);
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn volume_guid_uses_extended_namespace_and_drive_letter_uses_device_namespace() {
        assert_eq!(
            super::windows::volume_device_path(
                r"\\?\Volume{01234567-89ab-cdef-0123-456789abcdef}\"
            )
            .as_deref(),
            Some(r"\\?\Volume{01234567-89ab-cdef-0123-456789abcdef}")
        );
        assert_eq!(
            super::windows::volume_device_path(r"C:\").as_deref(),
            Some(r"\\.\C:")
        );
    }

    #[test]
    fn detected_endpoint_has_a_consistent_identity_format() {
        let path = std::env::current_exe().expect("current executable path");
        let endpoint = detect_endpoint(&path);
        if !endpoint.physical_id.is_empty() {
            assert!(
                endpoint
                    .physical_id
                    .split(',')
                    .all(|id| id.starts_with("disk:"))
            );
            assert_ne!(endpoint.kind, StorageKind::Network);
        }
    }
}
