cmake_minimum_required(VERSION 3.16)
project(oxide_cmake_demo LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 20)

add_compile_definitions(APP_MULTIPLIER=3 ENABLE_BANNER=1)
include_directories(${CMAKE_CURRENT_SOURCE_DIR}/include)

add_executable(cmake_demo main.cpp)
