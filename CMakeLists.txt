cmake_minimum_required(VERSION 3.10)
project(openclaw-gateway VERSION 1.0.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_executable(gateway gateway.cpp)

# io_uring 支持 (可选)
find_library(IOURING_LIB uring)
if(IOURING_LIB)
    target_compile_definitions(gateway PRIVATE USE_IO_URING)
    target_link_libraries(gateway ${IOURING_LIB})
    message(STATUS "io_uring enabled")
else()
    message(STATUS "io_uring not found, using simple mode")
endif()

install(TARGETS gateway DESTINATION bin)
