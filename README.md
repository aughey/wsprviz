# WSPRviz

**[Open WSPRviz](https://aughey.github.io/wsprviz/)**

Search [WSPR.live](https://wspr.live/) reports by callsign, UTC time range, and optional band. The default “Who received me” mode finds stations that heard your transmissions. Select “What I received” to find transmissions decoded by your receiver. The Leptos frontend runs entirely in the browser and queries WSPR.live directly over HTTPS, returning up to 500 spots, newest first. No application server, proxy, API key, or backend deployment is required.

Use the TX power filter to compare 500 mW, 1 W, 5 W, 10 W, 25 W, 50 W, and 100 W within the selected time range. These match the message's encoded power of 27, 30, 37, 40, 44, 47, and 50 dBm respectively. “All powers” includes every reported power. Filters are included in the WSPR.live database query before the 500-spot limit, and apply to both the map and table.

Search results include an OpenLayers map with OpenStreetMap tiles. Green stars identify your station and orange dots identify the other stations at the centers of their Maidenhead grid squares. The legend identifies their transmitter or receiver roles for the selected mode. Select a marker to see callsigns and grids. Repeated reports for the same station and grid share a marker. Invalid grid locations remain visible in the results table and are skipped on the map. OpenLayers 10.7.0 is bundled in `vendor/openlayers`, with its license. Map tiles require internet access.

## Run the app

Hover a report row to highlight its remote station on the map, or hover/focus a receiver or transmitter callsign or grid to highlight that station. Select any table column header to sort the loaded results; select it again to reverse the order. Numeric columns sort by value, and reports initially appear newest first.

Install Rust from https://rustup.rs/, then:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
trunk serve
```

Open http://127.0.0.1:8080. The form starts with `N9IOX` and the latest 24 hours in UTC. The start is inclusive and the end is exclusive. Trunk serves static assets locally and rebuilds changes; searches go directly from your browser to `https://db1.wspr.live/`.

Run `trunk build --release` to produce the static site in `dist/`, then publish that directory to any static host. Use an HTTP(S) host rather than opening `index.html` with `file://`, because the browser loads JavaScript modules and WebAssembly. Internet access is required for WSPR.live searches and map tiles; direct queries depend on WSPR.live continuing to allow cross-origin requests.

## GitHub Pages

The [Pages workflow](.github/workflows/pages.yml) builds and deploys `dist/` on pushes to `main`, or when run manually. In the repository's **Settings → Pages → Build and deployment**, select **GitHub Actions** as the source, then push the changes or run the workflow.

The workflow gets the site's base path from GitHub Pages and passes it to Trunk, so project sites such as `https://aughey.github.io/wsprviz/` and sites at the domain root can both load their assets. To preview a project-path build locally:

```sh
trunk build --release --public-url /wsprviz/
```

Serve the resulting `dist/` directory at `/wsprviz/` on your static host. There is no `/api/receptions` endpoint to configure.

## Query WSPR.live

The standalone Rust client can also run searches from the command line. See the [client README](wspr-live-client/README.md).

```sh
cd wspr-live-client
cargo run --example receiving -- 2026-11-17T00:00:00Z 2026-11-18T00:00:00Z N9IOX 14
```
