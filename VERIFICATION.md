# Nocturne verification

The reference build used Rust 1.101.0 for Windows x64. GPU benchmarks used an NVIDIA GeForce RTX 5090 at 3440×1440 and 3840×2160.

## Pixel coverage and draw time

Each scene was rendered offscreen at both native resolutions. The inspector read the GPU backbuffer at 150 points per scene, spaced 0.731 seconds apart with seed 0 and a 68% color ceiling. A black pixel has all three channels exactly zero. The table reports the **lowest** black coverage among the sampled frames.

| Scene | Black at 3440×1440 | Black at 3840×2160 | GPU at 3440×1440 | GPU at 3840×2160 |
| --- | ---: | ---: | ---: | ---: |
| Silk | 84.29% | 83.13% | 18.5 µs | 29.6 µs |
| Umbra | 89.57% | 86.02% | 66.3 µs | 133.7 µs |
| Medusa | 91.59% | 88.70% | 39.7 µs | 76.9 µs |
| Trefoil | 91.66% | 88.80% | 27.7 µs | 53.4 µs |
| Voyage | 91.46% | 87.78% | 6.9 µs | 12.7 µs |
| Bloom | 91.12% | 88.07% | 6.8 µs | 11.6 µs |
| Dunes | 87.47% | 87.08% | 12.9 µs | 17.2 µs |
| Prism | 92.31% | 89.67% | 8.9 µs | 17.3 µs |
| Fireflies | 86.96% | 85.36% | 39.5 µs | 76.3 µs |
| Echo | 91.47% | 88.54% | 16.2 µs | 23.6 µs |

Across these 3,000 frames the peak channel value was 173/255. No pixel stayed lit across all 150 samples of any scene at either resolution. The largest frame-wide arithmetic mean of RGB codes was 1.67% of full scale. These are samples of SDR output. They cannot predict physical brightness, electrical power, or panel lifetime.

The two timing columns use D3D11 GPU timestamps. Each entry is the median of seven runs, each averaging 32 repetitions of a clear, geometry upload and instanced draw. CPU scene generation, presentation and desktop composition are outside this measurement. Driver state, GPU clocks and other workloads affect the result.

## Native application checks

- Ran an actual SCR on a separate temporary Windows desktop, with a temporary local preferences directory. Verified the configuration window, saving, the full-screen preview and return path, precise monitor coverage, a display-change message, keyboard exit and mouse-button exit.
- Hosted a real preview child at 192×108 and resized it to 326×172. Closing its parent ended the saver. An invalid preview handle exited cleanly.
- Rendered the settings UI at 100% and 125% scale. Checked brightness limits and motion in landscape, portrait, ultrawide and square formats. Also ran a render test using Windows WARP.
- Ran two five-minute dual-display rotations at 30 FPS with 30-second scene changes. Sampled process time and memory for four seconds in each scene slot. Across the 20 samples, CPU usage averaged 5.86% of one logical processor and ranged from 3.51% to 9.37%. Working set ranged from 54.9 to 55.2 MiB. In both runs the process stayed alive after blackout, used zero measurable CPU time during the next five-second sample and exited on input. These measurements are specific to a noninteractive test desktop. Working set excludes dedicated GPU memory.
- Extracted the Windows ZIP, compared each file with the release artifacts, and exercised the extracted SCR independently. The 40-second preview video decoded as 1,200 frames at 30 FPS.
- Windows registration and changes to real power settings were deliberately left to the account owner. No physical monitor was switched off or disconnected for testing.

## Reproduce

From PowerShell in the checkout, with Cargo on PATH, run the following. The extended tests write screenshots under `captures` and use an isolated desktop for the Windows host check.

```powershell
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --release -- --include-ignored --nocapture --test-threads=1
cargo run --locked --release --example frames -- audit 3440 1440 0 0.68 150
cargo run --locked --release --example frames -- audit 3840 2160 0 0.68 150
```

To run the extended timer test, use the following in PowerShell.

```powershell
$env:NOCTURNE_SOAK = '1'
try {
    cargo test --locked --release --test windows_host -- --ignored --nocapture
} finally {
    Remove-Item Env:NOCTURNE_SOAK
}
```

To inspect a particular scene at a chosen time and brightness, replace `Medusa` with any scene name. Use `sheet` to render the whole collection.

```powershell
cargo run --release --example frames -- Medusa 1720 720 5.0 0.68 medusa.png
cargo run --release --example frames -- sheet 610 336 3.0 0.68 collection.png
```
