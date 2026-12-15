# Heavy views

## Charts

[Observable Plot's React guidance](https://observablehq.com/plot/getting-started#plot-in-react) draws a complex chart in the browser.
Hold an element with `useRef`, create the figure with `plot` in `useEffect`, and remove the figure in the effect's cleanup.
Insert the figure with [`replaceChildren`](https://developer.mozilla.org/en-US/docs/Web/API/Element/replaceChildren), which removes the holder's earlier children, so the holder keeps one figure when the effect runs again.

Put a table of the same values in the chart's `figcaption`, as the long description in [approach 3 of the complex images tutorial](https://www.w3.org/WAI/tutorials/images/complex/#approach-3-structurally-associating-the-image-and-its-adjacent-long-description-html5) does.
One project observed these rules with Plot 0.6.19.
It drew the marks in `currentColor`, so its charts followed the text color of both schemes.
It also hid each drawing from assistive technology, because the table held every value the drawing showed.

## Queries in the browser

Serve DuckDB-Wasm from the page's origin instead of a content delivery network.
Import the worker script and the WebAssembly module with Vite's [`?url` suffix](https://vite.dev/guide/assets#explicit-url-imports), as [DuckDB's Vite instantiation](https://duckdb.org/docs/1.5/clients/wasm/instantiation#vite) does, so the build fingerprints both files.
That example hands the `mvp` and `eh` bundles to `selectBundle`.
Serving the `eh` bundle alone keeps one engine in the build, but a browser without WebAssembly exception handling can't run it.

[DuckDB-Wasm](https://duckdb.org/docs/1.5/clients/wasm/extensions#available-extensions) fetches most extensions when a statement loads them, and [autoloading](https://duckdb.org/docs/1.5/clients/wasm/extensions#autoloading) is on by default.
The dev57 build of DuckDB-Wasm 1.33 fetched the JSON extension that `read_json` needs this way.
Set `autoinstall_known_extensions` and `autoload_known_extensions` to `false` first.
Copy each extension that the page needs for the engine's exact DuckDB version and platform.
Serve the copy with the page, and `LOAD` it by its URL on the page's origin.
[A copied extension keeps its signature](https://duckdb.org/docs/1.5/clients/wasm/extensions#extension-signing), and `LOAD` still checks it.
Update the engine and its copied extensions in one change.

Register the data with [`registerFileBuffer`](https://duckdb.org/docs/1.5/clients/wasm/data_ingestion#json), create the tables from it, and drop the file.
Then run `SET enable_external_access = false` and `SET lock_configuration = true`, as [DuckDB's security guide](https://duckdb.org/docs/1.5/operations_manual/securing_duckdb/overview#locking-configurations) describes.
The reader's SQL then reaches no file or URL and changes no setting.
Test the seal with statements that read a file, read a URL, load an extension, and change a setting, and expect each one to fail.
One project's tests found each of those statements refused after the two settings.
[`INSTALL` in DuckDB-Wasm](https://duckdb.org/docs/1.5/clients/wasm/extensions#install-and-load) only records where `LOAD` would fetch from, so it succeeds without a request.

Measure the build before adopting the engine.
One project ran DuckDB 1.5.4 through the dev57 build of DuckDB-Wasm 1.33 and its `eh` bundle.
The engine grew the saved container image from 13.9 MB to 22.6 MB.
The first visit of the SQL page fetched about 38 MB.

## Proving the split

Record the requests of the whole browser context with Playwright's [`request` event](https://playwright.dev/docs/api/class-browsercontext#browser-context-event-request).
The event's documentation names pages, but in one project's Chromium tests it also reported the fetches of DuckDB-Wasm's worker.
Assert that a page without the engine requests none of its files, and that the SQL page requests nothing from another origin.

## Large embedded files

A release build of [rust-embed](https://docs.rs/rust-embed/latest/rust_embed/struct.EmbeddedFile.html) holds each file in the binary and returns its `data` as `Cow::Borrowed`.
Wrap borrowed data in [`Bytes::from_static`](https://docs.rs/bytes/latest/bytes/struct.Bytes.html#method.from_static) for the response body.
`into_owned` copies the whole file for every request, which matters once an engine of tens of megabytes sits among the files.
