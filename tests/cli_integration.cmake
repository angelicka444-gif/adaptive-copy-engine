file(REMOVE_RECURSE "${TEST_ROOT}")
file(MAKE_DIRECTORY "${TEST_ROOT}/out")
set(source "${TEST_ROOT}/source file.txt")
set(destination "${TEST_ROOT}/out/copied file.txt")
file(WRITE "${source}" "ACE CLI integration payload\n")

execute_process(
  COMMAND "${ACE_CLI}" copy "${source}" "${destination}"
  RESULT_VARIABLE copy_result
  OUTPUT_VARIABLE copy_output
  ERROR_VARIABLE copy_error)
if(NOT "${copy_result}" STREQUAL "0")
  message(FATAL_ERROR "CLI file copy failed (${copy_result}): ${copy_error}")
endif()
execute_process(COMMAND "${CMAKE_COMMAND}" -E compare_files "${source}" "${destination}"
  RESULT_VARIABLE compare_result)
if(NOT "${compare_result}" STREQUAL "0")
  message(FATAL_ERROR "CLI destination bytes differ from source")
endif()

execute_process(
  COMMAND "${ACE_CLI}" copy "${source}" "${destination}"
  RESULT_VARIABLE conflict_result
  OUTPUT_VARIABLE conflict_output
  ERROR_VARIABLE conflict_error)
if(NOT "${conflict_result}" STREQUAL "2")
  message(FATAL_ERROR "Expected file conflict exit code 2, got ${conflict_result}")
endif()

set(tree_source "${TEST_ROOT}/source tree")
set(tree_destination "${TEST_ROOT}/destination tree")
file(MAKE_DIRECTORY "${tree_source}/nested" "${tree_source}/empty")
file(WRITE "${tree_source}/root.txt" "root payload\n")
file(WRITE "${tree_source}/nested/child.txt" "nested payload\n")
execute_process(
  COMMAND "${ACE_CLI}" copy "${tree_source}" "${tree_destination}"
  RESULT_VARIABLE tree_result
  OUTPUT_VARIABLE tree_output
  ERROR_VARIABLE tree_error)
if(NOT "${tree_result}" STREQUAL "0")
  message(FATAL_ERROR "CLI directory copy failed (${tree_result}): ${tree_error}")
endif()
foreach(relative_path IN ITEMS "root.txt" "nested/child.txt")
  execute_process(
    COMMAND "${CMAKE_COMMAND}" -E compare_files
      "${tree_source}/${relative_path}" "${tree_destination}/${relative_path}"
    RESULT_VARIABLE tree_compare_result)
  if(NOT "${tree_compare_result}" STREQUAL "0")
    message(FATAL_ERROR "CLI tree destination differs for ${relative_path}")
  endif()
endforeach()
if(NOT IS_DIRECTORY "${tree_destination}/empty")
  message(FATAL_ERROR "CLI tree copy did not preserve an empty directory")
endif()

execute_process(
  COMMAND "${ACE_CLI}" copy "${tree_source}" "${tree_destination}"
  RESULT_VARIABLE tree_conflict_result
  OUTPUT_VARIABLE tree_conflict_output
  ERROR_VARIABLE tree_conflict_error)
if(NOT "${tree_conflict_result}" STREQUAL "2")
  message(FATAL_ERROR "Expected tree conflict exit code 2, got ${tree_conflict_result}")
endif()
