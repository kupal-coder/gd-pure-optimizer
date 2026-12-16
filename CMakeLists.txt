cmake_minimum_required(VERSION 3.21)
project(GDPureOptimize VERSION 1.0.0 LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_VISIBILITY_PRESET hidden)

if(NOT ANDROID)
    message(FATAL_ERROR "GPO currently supports Android builds only.")
endif()
if(NOT DEFINED ENV{GEODE_SDK})
    message(FATAL_ERROR "Set GEODE_SDK to the Geode SDK directory.")
endif()

# Cargo emits a static C ABI library for the exact ABI selected by the NDK.
if(ANDROID_ABI STREQUAL "arm64-v8a")
    set(GPO_RUST_TARGET aarch64-linux-android)
elseif(ANDROID_ABI STREQUAL "armeabi-v7a")
    set(GPO_RUST_TARGET armv7-linux-androideabi)
else()
    message(FATAL_ERROR "Unsupported Android ABI '${ANDROID_ABI}'; use arm64-v8a or armeabi-v7a.")
endif()
find_program(CARGO_EXECUTABLE cargo REQUIRED)
set(GPO_CARGO_DIR "${CMAKE_CURRENT_BINARY_DIR}/cargo")
set(GPO_RUST_LIB "${GPO_CARGO_DIR}/${GPO_RUST_TARGET}/release/libgpo_core.a")
add_custom_command(
    OUTPUT "${GPO_RUST_LIB}"
    COMMAND ${CMAKE_COMMAND} -E env "CARGO_TARGET_DIR=${GPO_CARGO_DIR}"
        "${CARGO_EXECUTABLE}" build --release --offline --locked
        --manifest-path "${CMAKE_CURRENT_SOURCE_DIR}/rust/Cargo.toml"
        --target "${GPO_RUST_TARGET}"
    DEPENDS rust/Cargo.toml rust/Cargo.lock rust/src/lib.rs rust/src/batching.rs rust/src/render_metrics.rs rust/src/gles_probe.rs rust/src/gles_self_test.rs
    WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
    COMMENT "Building GPO Rust policy for ${GPO_RUST_TARGET}"
    VERBATIM
)
add_custom_target(gpo_rust_build DEPENDS "${GPO_RUST_LIB}")
add_library(gpo_rust STATIC IMPORTED GLOBAL)
set_target_properties(gpo_rust PROPERTIES IMPORTED_LOCATION "${GPO_RUST_LIB}")
add_dependencies(gpo_rust gpo_rust_build)

add_library(${PROJECT_NAME} SHARED src/main.cpp)
target_link_libraries(${PROJECT_NAME} gpo_rust log EGL GLESv2 ${CMAKE_DL_LIBS} m)
add_subdirectory($ENV{GEODE_SDK} ${CMAKE_CURRENT_BINARY_DIR}/geode)
setup_geode_mod(${PROJECT_NAME})
