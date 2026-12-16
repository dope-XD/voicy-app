#!/usr/bin/env bash
# Source this before building Voicy on Windows (Git Bash):
#   source scripts/voicy-env.sh && bun run tauri build --no-bundle
#
# Why: the standalone CMake 3.29 on PATH does not know the
# "Visual Studio 18 2026" generator that Build Tools 2026 needs, so the
# transcribe-cpp build script must use the CMake bundled with Build Tools.
# The Vulkan SDK is needed for the GPU (Vulkan) speech backend.

export PATH="$LOCALAPPDATA/Microsoft/WinGet/Links:/c/VulkanSDK/1.4.363.0/Bin:$PATH"
export VULKAN_SDK='C:\VulkanSDK\1.4.363.0'
export CMAKE='C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin\cmake.exe'
