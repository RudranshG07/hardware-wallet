# Distributed under the OSI-approved BSD 3-Clause License.  See accompanying
# file Copyright.txt or https://cmake.org/licensing for details.

cmake_minimum_required(VERSION 3.5)

file(MAKE_DIRECTORY
  "/Users/rudranshg/multichain-hardware-wallet/firmware/.embuild/espressif/esp-idf/v5.1.2/components/bootloader/subproject"
  "/Users/rudranshg/multichain-hardware-wallet/firmware/target/xtensa-esp32-espidf/release/build/esp-idf-sys-f0f0bb1271c2dc7b/out/build/bootloader"
  "/Users/rudranshg/multichain-hardware-wallet/firmware/target/xtensa-esp32-espidf/release/build/esp-idf-sys-f0f0bb1271c2dc7b/out/build/bootloader-prefix"
  "/Users/rudranshg/multichain-hardware-wallet/firmware/target/xtensa-esp32-espidf/release/build/esp-idf-sys-f0f0bb1271c2dc7b/out/build/bootloader-prefix/tmp"
  "/Users/rudranshg/multichain-hardware-wallet/firmware/target/xtensa-esp32-espidf/release/build/esp-idf-sys-f0f0bb1271c2dc7b/out/build/bootloader-prefix/src/bootloader-stamp"
  "/Users/rudranshg/multichain-hardware-wallet/firmware/target/xtensa-esp32-espidf/release/build/esp-idf-sys-f0f0bb1271c2dc7b/out/build/bootloader-prefix/src"
  "/Users/rudranshg/multichain-hardware-wallet/firmware/target/xtensa-esp32-espidf/release/build/esp-idf-sys-f0f0bb1271c2dc7b/out/build/bootloader-prefix/src/bootloader-stamp"
)

set(configSubDirs )
foreach(subDir IN LISTS configSubDirs)
    file(MAKE_DIRECTORY "/Users/rudranshg/multichain-hardware-wallet/firmware/target/xtensa-esp32-espidf/release/build/esp-idf-sys-f0f0bb1271c2dc7b/out/build/bootloader-prefix/src/bootloader-stamp/${subDir}")
endforeach()
if(cfgdir)
  file(MAKE_DIRECTORY "/Users/rudranshg/multichain-hardware-wallet/firmware/target/xtensa-esp32-espidf/release/build/esp-idf-sys-f0f0bb1271c2dc7b/out/build/bootloader-prefix/src/bootloader-stamp${cfgdir}") # cfgdir has leading slash
endif()
