#![recursion_limit = "256"]

#[cfg(feature = "ssr")]
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    use actix_files::Files;
    use actix_web::dev::Service;
    use actix_web::middleware::Compress;
    use actix_web::middleware::Condition;
    use actix_web::*;
    use leptos::config::get_configuration;
    use leptos::prelude::*;
    use leptos_actix::{LeptosRoutes, generate_route_list};
    use leptos_meta::MetaTags;
    use merzah::app::*;
    use merzah::database::connection::{ReadFallback, init_db, warm_read_fallback};
    use merzah::jobs::event_rotation::start_scheduler;

    let db = init_db().await;
    let fallback = web::Data::new(ReadFallback::new());
    let warmup = fallback.clone();
    tokio::spawn(async move { warm_read_fallback(&warmup).await });
    let db_for_scheduler = db.clone();

    tokio::spawn(async move {
        loop {
            match start_scheduler(db_for_scheduler.clone()).await {
                Ok(()) => break,
                Err(e) => {
                    tracing::error!("Scheduler failed, retrying in 5s: {:?}", e);
                    tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                }
            }
        }
    });

    let conf = get_configuration(None).unwrap();
    let addr = conf.leptos_options.site_addr;

    HttpServer::new(move || {
        // Generate the list of routes in your Leptos App
        let routes = generate_route_list(App);
        let leptos_options = &conf.leptos_options;
        let site_root = leptos_options.site_root.clone().to_string();

        println!("listening on http://{}", &addr);

        App::new()
            // Assets are served under versioned filenames (e.g. logo.webp);
            // cache them immutably so repeat visits never refetch them.
            .wrap_fn(|req, srv| {
                let is_asset = req.path().starts_with("/assets/");
                let fut = srv.call(req);
                async move {
                    let mut res = fut.await?;
                    if is_asset {
                        res.headers_mut().insert(
                            actix_web::http::header::CACHE_CONTROL,
                            actix_web::http::header::HeaderValue::from_static(
                                "public, max-age=31536000, immutable",
                            ),
                        );
                    }
                    Ok(res)
                }
            })
            // serve JS/WASM/CSS from `pkg`
            .service(
                web::scope("/pkg")
                    // Recompressing the large debug WASM on every local reload
                    // costs more than transferring it over loopback.
                    .wrap(Condition::new(!cfg!(debug_assertions), Compress::default()))
                    .service(Files::new("", format!("{site_root}/pkg"))),
            )
            // serve other assets from the `assets` directory
            .service(Files::new("/assets", &site_root))
            // serve the favicon from /favicon.ico
            .service(favicon)
            .leptos_routes(routes, {
                let leptos_options = leptos_options.clone();
                move || {
                    view! {
                        <!DOCTYPE html>
                        <html lang="en">
                            <head>
                                <meta charset="utf-8"/>
                                <meta name="viewport" content="width=device-width, initial-scale=1"/>

                                // The `leaflet` crate (used by leptos-leaflet) binds to the
                                // global `L` namespace of the Leaflet JS library, so the
                                // library has to be loaded before the WASM hydrates. Without
                                // it the map throws `ReferenceError: L is not defined`.
                                // `defer` keeps the parsing non-blocking, while the script
                                // still runs before the (deferred) hydration module.
                                <script defer src="https://unpkg.com/leaflet@1.9.4/dist/leaflet.js"></script>

                                <AutoReload options=leptos_options.clone() />
                                <HydrationScripts options=leptos_options.clone()/>
                                <MetaTags/>
                            </head>
                            <body>
                                <App/>
                            </body>
                        </html>
                    }
                }
            })
            .app_data(web::Data::new(leptos_options.to_owned()))
            .app_data(web::Data::new(db.clone()))
            .app_data(fallback.clone())
    })
    .bind(&addr)?
    .run()
    .await
}

#[cfg(feature = "ssr")]
#[actix_web::get("favicon.ico")]
async fn favicon(
    leptos_options: actix_web::web::Data<leptos::config::LeptosOptions>,
) -> actix_web::Result<actix_files::NamedFile> {
    let leptos_options = leptos_options.into_inner();
    let site_root = &leptos_options.site_root;
    Ok(actix_files::NamedFile::open(format!(
        "{site_root}/favicon.ico"
    ))?)
}

#[cfg(not(any(feature = "ssr", feature = "csr")))]
pub fn main() {
    // no client-side main function
    // unless we want this to work with e.g., Trunk for pure client-side testing
    // see lib.rs for hydration function instead
    // see optional feature `csr` instead
}

#[cfg(all(not(feature = "ssr"), feature = "csr"))]
pub fn main() {
    // a client-side main function is required for using `trunk serve`
    // prefer using `cargo leptos serve` instead
    // to run: `trunk serve --open --features csr`
    use merzah::app::*;

    console_error_panic_hook::set_once();

    leptos::mount::mount_to_body(App);
}
