# GD Pure Optimize (GPO)

GPO is an early **Android-only Geode mod** for Geometry Dash 2.2091. During gameplay it skips the individual draw call for empty particle quads, and reduces the emission rate of newly created **custom level particle systems**. The default emission is 50% of the original rate; the Geode mod settings offer 0–100% and a master off switch for both optimizations. The empty-draw switch takes effect immediately. Reload the level after changing emission or disabling GPO, since systems can be pooled. The editor is left alone.

This is a foundation, not a universal FPS booster: levels without custom particles may see no improvement. Visual effects can change or disappear, especially at 0%; some levels use particles as visual cues. Test before playing seriously. It does not change physics, object collision, level data, or the game's frame rate. FPS improvements are not guaranteed, and the mod has not yet been validated on a physical device. iOS is not supported by this initial build.

## Build and install

1. Install the [Geode SDK and CLI](https://docs.geode-sdk.org/getting-started/) 6.1.0, the Android NDK and CMake as required by Geode, and set `GEODE_SDK` to the SDK directory.
2. From this directory, run `geode build -p android64` (or `geode build -p android32` for a 32-bit device). Use the CLI's help if your installed version uses different platform options.
3. Install the resulting `.geode` package via Geode on a compatible Android device. In Geode's installed mods list, open GPO's settings; reload the level after changes.

## Test the policy on a desktop

```sh
c++ -std=c++17 -Wall -Wextra -pedantic tests/particle_policy.cpp -o /tmp/gpo-test
/tmp/gpo-test
```

## Device validation

Compare the same decorated level and section with GPO disabled and enabled, using the same graphics settings and a stable device temperature. Record FPS/frame times and check particles, important visual cues, deaths, practice mode, restarts, and returning to the editor. Try 100%, 50%, 0%, and disabled; reload the level for each. Check interactions with other rendering mods. Report the device, GD/Geode versions, level, and settings with any issue.

## Architecture and limitations

`ParticlePolicy.hpp` holds game-independent decisions. The emission hook applies its bounded policy only when a custom system is created, preserving the game's pool and avoiding repeated scaling. Systems already created retain their previous rate until recreated; other mods or the game may also alter a system after creation.

The empty-draw fast path is a classic **early-out**: an unbatched particle system with zero live particles has no particle geometry to draw, so its individual quad draw is bypassed during gameplay. Simulation and node visits still run; batched particles and level-object batches are not optimized by this hook. The check itself has a cost, so any benefit needs measurement. This does not reduce particle allocation, optimize decorated object batches, or promise a memory reduction. We deliberately don't guess off-screen bounds, reorder transparent sprites, shrink live particle buffers, or change physics and triggers: those can break visuals or gameplay.

Research: [Cocos particle-system API](https://docs.cocos2d-x.org/api-ref/cplusplus/V3.15/db/dd9/classcocos2d_1_1_particle_system.html) describes emission and live particle counts; [MinimumReborn](https://github.com/ziyyhhk/MinimumReborn) discusses empty draw fast-outs and why GD's object batches bypass individual sprite draw hooks. Its results were measured on Windows and should not be assumed to apply to Android. The [Android GD Optimizer example](https://github.com/Amir708bsbab/Gd-Optimizer-builded) demonstrates the Geode particle draw hook; its more aggressive particle-hiding behavior is not used here. These are design references, not validation of GPO.
