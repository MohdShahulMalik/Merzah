# Education HTTP benchmarks

Run with Docker on an idle machine:

```sh
cargo test --locked --release --features ssr --test integration education_http_benchmark -- --ignored --nocapture
```

The benchmark starts the Actix app and uses the integration suite's SurrealDB v3 container. It seeds 4 tracks, then expands to 32. Each track has 10 published courses and 2 drafts. One educator owns all courses and has no enrollments. The page requests use that educator's session.

Each case warms up with 5 requests and measures 80 requests with 1 and 4 in flight. The client reuses connections. Latency measures the entire HTTP response through the last body byte, including streamed HTML. The benchmark checks each response after timing it. Requests per second includes validation. A failed request or unexpected result count stops the run.

Compare the same benchmark files on both revisions with the same Docker image, CPU allocation and build flags. Repeat runs to check variance. `0-0 short` is a selective search, `absent` returns no courses and `course` matches all published courses. The Learn page uses the catalog and filters in the browser. Its timings are separate from the search API.

These are warm loopback measurements. They exclude browser hydration, asset downloads, network distance and production traffic patterns.

## Local results

Baseline `c4144fd` compared with the track count and search changes on SurrealDB 3.3.5. Each cell shows baseline / final latency in milliseconds. Each run measured 2,560 requests.

| Published | Case | 1 client p50 | 1 client p95 | 4 clients p50 | 4 clients p95 |
| ---: | --- | ---: | ---: | ---: | ---: |
| 40 | Tracks | 37.67 / 25.94 | 55.37 / 29.18 | 129.70 / 99.64 | 168.46 / 121.89 |
| 40 | Selective | 30.46 / 25.05 | 41.31 / 27.10 | 124.01 / 96.42 | 166.79 / 120.91 |
| 40 | No matches | 31.79 / 25.50 | 45.51 / 27.65 | 184.94 / 95.65 | 299.74 / 118.71 |
| 40 | All matches | 57.75 / 26.07 | 82.33 / 28.00 | 204.28 / 95.56 | 395.27 / 120.14 |
| 320 | Tracks | 98.93 / 25.25 | 140.08 / 27.24 | 290.52 / 94.47 | 415.40 / 118.40 |
| 320 | Selective | 89.01 / 26.94 | 146.82 / 32.00 | 495.36 / 95.33 | 644.94 / 129.78 |
| 320 | No matches | 158.98 / 28.21 | 237.13 / 34.15 | 399.91 / 95.72 | 627.67 / 125.75 |
| 320 | All matches | 61.83 / 29.12 | 93.60 / 31.60 | 150.42 / 100.52 | 385.35 / 122.72 |

The host restarted between runs. The unchanged 320-course catalog also improved from 42.81 to 32.52 ms at one client, so the differences include host variability. The clearest result is scaling: increasing the track count from 4 to 32 now takes one database round trip in both cases, instead of 5 and 33. Search still scans published courses but sends only matches to the app. The baseline returned incorrect counts for tracks with multiple courses. The regression test checks the corrected totals separately.
