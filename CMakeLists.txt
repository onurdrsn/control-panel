# **************************************************************************** #
#                                                                              #
#   File:    CMakeLists.txt                                                    #
#   By:      onurdrsn <github.com/onurdrsn>                                    #
#   Created: 2026/12/27                                                        #
#   Project: control-panel                                                     #
#   Purpose: CMake wrapper around Cargo — build targets, CTest suites and the  #
#            user install step                                                 #
#                                                                              #
# **************************************************************************** #

cmake_minimum_required(VERSION 3.16)
project(control-panel VERSION 1.0.1 LANGUAGES NONE)

find_program(CARGO cargo REQUIRED)

if(CMAKE_BUILD_TYPE STREQUAL "Debug")
    set(CARGO_PROFILE_FLAG "")
    set(CARGO_OUT_DIR "debug")
else()
    set(CARGO_PROFILE_FLAG "--release")
    set(CARGO_OUT_DIR "release")
endif()

set(CARGO_TARGET_DIR "${CMAKE_SOURCE_DIR}/target")

add_custom_target(control_panel ALL
    COMMAND ${CARGO} build ${CARGO_PROFILE_FLAG} -p cp-gui -p cp-helper
    WORKING_DIRECTORY ${CMAKE_SOURCE_DIR}
    COMMENT "Building control-panel and control-panel-helper (${CARGO_OUT_DIR})"
    USES_TERMINAL)

add_custom_target(norm
    COMMAND ${CARGO} run --quiet -p cp-norm -- .
    WORKING_DIRECTORY ${CMAKE_SOURCE_DIR}
    COMMENT "Checking the project norm")

add_custom_target(user_install
    COMMAND ${CMAKE_SOURCE_DIR}/scripts/install.sh
    WORKING_DIRECTORY ${CMAKE_SOURCE_DIR}
    COMMENT "Installing to ~/.local/bin and the application menu"
    USES_TERMINAL)

enable_testing()
add_test(NAME unit-tests COMMAND ${CARGO} test --workspace WORKING_DIRECTORY ${CMAKE_SOURCE_DIR})
add_test(NAME norm COMMAND ${CARGO} run --quiet -p cp-norm -- . WORKING_DIRECTORY ${CMAKE_SOURCE_DIR})
add_test(NAME format COMMAND ${CARGO} fmt --all -- --check WORKING_DIRECTORY ${CMAKE_SOURCE_DIR})

set(CP_BIN_EXT "")
if(WIN32)
    set(CP_BIN_EXT ".exe")
endif()
install(PROGRAMS "${CARGO_TARGET_DIR}/${CARGO_OUT_DIR}/control-panel${CP_BIN_EXT}" DESTINATION bin)
install(PROGRAMS "${CARGO_TARGET_DIR}/${CARGO_OUT_DIR}/control-panel-helper${CP_BIN_EXT}"
    DESTINATION libexec/control-panel)
