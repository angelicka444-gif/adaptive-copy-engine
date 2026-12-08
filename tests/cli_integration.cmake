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
  message(FATAL_ERROR "CLI copy failed (${copy_result}): ${copy_error}")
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
  message(FATAL_ERROR "Expected conflict exit code 2, got ${conflict_result}")
endif()
