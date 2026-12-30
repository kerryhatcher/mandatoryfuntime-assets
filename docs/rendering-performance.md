# Thumbnail and XYZ rendering performance

## Implemented changes and validation

The optimized extension uses PyO3 0.30.1, wgpu 31.0.1 and fast_image_resize 6.2.0. Two ordered readbacks share Vulkan attachments and reusable uniforms. The XYZ encoder queue holds at most 192 MiB of unprocessed RGBA data at the current resolution, separate from the two 16 MiB readbacks, image processing scratch space and scene data. The [web guide](../web/README.md) describes profiling and encoding settings.

### Five-site builds

Compared the original renderer at `504048d3` with the upgrade on an RTX 3060, both compiled in release mode. Each run built the same 73 blocks for the five staged authored sites into a fresh temporary directory, repeated the unchanged build, then changed only Triangle Plaza’s fingerprint. The table shows medians of three runs. Timings include the tile build and final content hashing. They exclude compilation, staging and generation of the satellite index.

| Measurement | Original | Upgraded |
| --- | ---: | ---: |
| Cold build | 5.78 s | 4.65 s |
| Unchanged, zero draws | 0.087 s | 0.106 s |
| Triangle Plaza invalidation, six draws | 0.73 s | 0.77 s |
| Process user CPU time across all three steps | 28.89 s | 11.34 s |
| Peak resident memory | 1,428 MiB | 1,288 MiB |
| Published PNG bytes | 14,809,872 | 14,797,909 |

Cold time fell about 20%. Cold runs ranged from 5.58–7.70 seconds before and 4.50–5.32 seconds after. Small incremental jobs showed no consistent speedup. One upgraded Mesa llvmpipe run took 7.53 seconds cold and 0.115 seconds warm. A separate profiled GPU run with fast PNGs produced 18,418,629 bytes. Across its 79 draws, Vulkan pass time was 0.17 ms p50 and 0.56 ms p95. Host submit-to-readback latency was 26.21 ms p50 and 187.79 ms p95 including queueing.

All 2,056 tile locations matched the earlier GPU build. All 1,400 zoom-23 PNGs matched byte for byte. For the remaining levels the mean absolute RGB differences after compositing over black and white were 0.016 and 0.020 on a 0–255 scale. Single-buffer and queued outputs had identical content hashes.

For a prepared Triangle Plaza scene, rendering a 640² thumbnail including WebP encoding fell from 60.42 ms to 36.76 ms (median of 11 warmed calls per version). Drawing and resizing alone fell from 35.07 to 5.01 ms. Repeating a release preview of the scene and its two models skipped all geometry work. Removing one WebP rebuilt that file. Changing the terrain digest rebuilt the terrain and scene.

### Catalog scheduling

The scheduler evaluates triangle bounds for sites spanning more than 64 blocks, using the renderer’s float32 vertex positions and a two-native-pixel margin. The 996-source catalog went from 30,316 to 17,339 scheduled blocks (42.8% fewer). The initial schedule took 6.9–9.8 seconds and a cached schedule took 0.025–0.055 seconds. On RS10-0008 and S072-0172, 24 randomly sampled excluded neighbors per site all rendered transparent. Full-catalog elapsed time and exhaustive pixel equivalence remain unmeasured.

## Original research

Research on 2026-12-30 against commit `504048d3`. The tests used the staged Macon catalog, an RTX 3060, Rust 1.100.1 and the current Vulkan renderer built with `--release`. The experiments ran outside the production pipeline. No production dependency or output format changed.

## Decisions in priority order

1. **Build the Rust extension in release mode and measure the full job.** [The loader](../web/vulkan_renderer.py) currently runs `cargo build` without a profile. [Cargo defaults](https://doc.rust-lang.org/cargo/reference/profiles.html) give the development profile no optimization. Disabling debug symbols alone leaves that setting unchanged. Use `cargo build --release --locked --manifest-path tools/renderer/Cargo.toml` for benchmarks and registry builds. Record GPU name, cache hits, CPU time, peak memory, total bytes and elapsed time. Separate mesh loading, projection, upload, drawing, readback, resizing, encoding, hashing and disk writes.
2. **Avoid empty tiles before drawing.** Build a conservative occupancy grid from projected triangle bounds for large scenes. Keep the current whole-scene path for small sites. Preserve every overlapping site and its draw order. Skip an entire block only when no scene can touch it. This saves readback, resizing and file work as well as GPU work.
3. **Use SIMD resizing in both pipelines.** Prototype [fast_image_resize 6.2.0](https://docs.rs/fast_image_resize/6.2.0/fast_image_resize/) with RGBA8, Lanczos3, alpha weighting and one reusable resizer per worker. Keep the current resize dimensions and sample directly from the native block at each level. Retain the existing encoders initially to isolate the effect. Validate edges before updating golden images.
4. **Cache complete thumbnail work.** [release_previews](../web/thumbs.py) currently decodes and draws every input. Check the cache before calling `scene_geometry`. Fingerprint input assets, child meshes and textures, surface recipes, camera, lighting, dimensions, resize settings, renderer revision and output quality. Include whichever boundary file the map uses. Validate output presence, sizes and metadata before reuse. Preserve the previous map index until new outputs are complete. Invalidate only affected blocks and their ancestors when a site moves.
5. **Overlap CPU work and GPU readback if profiling still shows stalls.** Keep two or three readback buffers in flight. Put bounds on pending work in bytes. At 2048² RGBA8 each readback is 16 MiB, and twelve queued Python frames alone can retain 192 MiB. Each additional readback slot can reuse the same GPU render targets if commands are ordered. Recycle the slot only after dropping the mapped view and unmapping. Use one bounded encoding pool and release the GIL for independent native work with [PyO3 detach](https://pyo3.rs/main/parallelism). Do not hold a Python reference or mapped GPU slice past its safe lifetime. Avoid nesting a Rayon pool inside the existing twelve Python workers.

## Measurements

### Where the time goes

Triangle Plaza's 640² thumbnail uses a 1280² render. Median times for 11 warm runs after three warmups were 3.80 ms for drawing and reading an already uploaded mesh, 44.66 ms for the existing render call including packing, upload, readback, flipping and resizing, and 69.43 ms with WebP quality 92 written to a temporary file. These are nested measurements. Loading and preparing geometry was separate. They are not a comparison against the previous OpenGL implementation.

A 2048² map block takes up to 85 output tiles across zooms 20–23. The following probes used one site at a time and resident geometry. Filtered draws kept triangles whose projected bounding box intersected the block plus a 1 cm guard, in original order. Filtering and transfer were outside the draw timings. Every tested pair returned identical RGBA bytes.

| Scene and zoom-20 block | Full triangles | Filtered | Full draw and read | Filtered draw and read | Current block processing |
| --- | ---: | ---: | ---: | ---: | ---: |
| Triangle Plaza 280702/422930 | 13,179 | 3,094 | 3.49 ms | 3.43 ms | 277 ms |
| Cherokee Brick Mine 280740/423103 | 440,791 | 112 | 13.49 ms | 12.14 ms | 388 ms |
| Railroad Overpass 280750/422918 | 1,133,070 | 2,195 | 9.42 ms | 9.70 ms | 500 ms |

Block processing measured [encode_block](../web/xyz_tiles.py) in isolation, including flipping, resizing, slicing, alpha checks, PNG and temporary output files. Medians used three measured iterations after three warmups. The build overlaps that stage across workers. These timings cannot be added together to predict whole-build time. Reducing triangles alone had little effect on these three occupied blocks.

### Empty block candidates

The checkout's 996 map sources produced **30,316 distinct blocks** and 37,201 site-to-block assignments. The current scheduler takes the rectangular extent of each site. I projected the three scenes above with the existing coordinate transforms, then counted all zoom-20 cells touched by each triangle's bounding rectangle. I retained the original rectangular coverage for every other source and took the union.

| Site | Original blocks | Blocks with triangle candidates |
| --- | ---: | ---: |
| RS10-0008 | 12,720 | 5,609 |
| S072-0172 | 5,893 | 2,620 |
| Triangle Plaza | 6 | 5 |

The union fell to **20,458 blocks**, a potential reduction of 9,858 or 32.5%. This is an estimate of scheduled work, not measured elapsed time. The count used unpadded double-precision coordinates. For production use the same coordinates as the vertex shader, expand bounds for rounding and multisampling, and verify that no formerly nonempty tile disappears. Use all geometry, including overhangs and props. A parcel polygon alone would miss them.

Use a simple grid first. Add four signed corner updates for each triangle's inclusive block rectangle, then take cumulative sums on both axes. Cache the resulting occupied runs by geometry and projection version. Keep separate empty-block cache records so deleted sites cannot leave stale tiles. If arbitrary viewports later matter, [rstar bulk loading](https://docs.rs/rstar/latest/rstar/struct.RTree.html) supports rectangle queries. For finer culling consider [meshoptimizer spatial clusters](https://github.com/zeux/meshoptimizer#clusterizer) only after measuring the remaining vertex cost.

### Resize and PNG probes

The same Triangle Plaza RGBA bytes went to Pillow and a temporary optimized Rust program. Inputs were already decoded and flipped. The Rust program reused destination and scratch buffers. Each figure is the median of 11 timed iterations after three warmups. Ranges show two Rust runs. These exclude Python bindings, GPU work, image encoding and disk output.

| Resize operation | Pillow Lanczos | Rust Lanczos3 |
| --- | ---: | ---: |
| 1280² → 640² | 29.62 ms | 2.67–2.85 ms |
| 2048² → 1024², 512² and 256² | 203.63 ms | 26.92–27.72 ms |

The outputs differed. Mean absolute RGBA difference on a 0–255 scale was 0.151 for the thumbnail and 0.036–0.074 for the smaller tile levels. Maximum alpha differences were 10 and 7. The thumbnail had 654 pixels switch between zero and nonzero alpha. Check transparent edges over black and white, tile occupancy, seams between blocks and parent levels. Inspect whether MSAA resolves have already weighted RGB by alpha before applying [alpha-aware filtering](https://docs.rs/fast_image_resize/latest/fast_image_resize/struct.ResizeOptions.html).

For 22 nonempty native 256² tiles from that block, in-memory [PNG compression](https://docs.rs/png/latest/png/enum.Compression.html) gave the following results. Each encoder received the same original pixels.

| Encoder | Median for 22 | Total bytes |
| --- | ---: | ---: |
| Pillow level 1 | 25.5 ms | 74,062 |
| png 0.18.1 Balanced | 27.1 ms | 70,435 |
| png 0.18.1 Fast | 3.0 ms | 133,593 |
| png 0.18.1 Fastest | 1.6 ms | 158,792 |

Keep the current publication encoding for now. Fast is a candidate for local previews. Include the encoding preset in cache identity if both paths coexist.

## Upgrade strategy

- The [renderer](../tools/renderer/Cargo.toml) pins wgpu 25.0.2 and resolves PyO3 0.27.2. Test [wgpu 31.0.1](https://docs.rs/wgpu/31.0.1/wgpu/) and [PyO3 0.30.1](https://pyo3.rs/v0.30.1/migration) in separate changes. Retain the Python 3.12 stable ABI, explicit CPU/GPU selection and Mesa CI. Check device limits, 4× MSAA support, shader validation, padding of narrow textures and readback behavior. No speedup from either upgrade has been measured.
- Measure GPU time separately from host latency. Check timestamp support and use pass timestamp writes with [Queue::get_timestamp_period](https://docs.rs/wgpu/31.0.1/wgpu/struct.Queue.html#method.get_timestamp_period). Keep a wall-clock fallback. The [wgpu-profiler registry](https://index.crates.io/wg/pu/wgpu-profiler) lists 0.23 for wgpu 25 and 0.28 for wgpu 30. Avoid pulling a second wgpu major into a 31 upgrade. Use native timestamps until a compatible release is verified.
- The [draw path](../tools/renderer/src/lib.rs) allocates a uniform buffer and bind group for every draw. Reuse them per in-flight slot and update the 16 bytes through [Queue::write_buffer](https://docs.rs/wgpu/31.0.1/wgpu/struct.Queue.html#method.write_buffer). Keep mapped callbacks short and avoid a blocking poll after every submission. See [wgpu buffer mapping](https://docs.rs/wgpu/latest/wgpu/struct.Buffer.html) and [NVIDIA Vulkan guidance](https://developer.nvidia.com/blog/vulkan-dos-donts/).
- Try discarding the multisample attachment after resolving, preserving the single-sample color output and thumbnail path. Maintain a small byte-limited cache for repeated thumbnail dimensions if frame recreation is measurable. Move the vertical flip into the shader only with a coordinated change to both readers and a north-up regression test.

## Acceptance tests

Run cold and warm builds on the same GPU and CPU fallback. Include a blank block, a dense downtown overlap, the two large sites, a park stair edge, a thin diagonal and a transparent prop. Record total wall time, p50/p95 block times, output bytes, peak memory and cache hit counts. For scheduling changes require identical decoded pixels and coverage. For a new resampler review visual differences and explicitly version the cache. Verify that a second unchanged run skips rendering and that changing one site rebuilds exactly its affected outputs.
