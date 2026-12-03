#[cfg(any(test, target_arch = "wasm32"))]
mod clock {
    include!(env!("LARAVEL_CLOCK_PLATFORM"));
}

#[cfg(any(test, target_arch = "wasm32"))]
fn read_clocks() -> std::time::Duration {
    let started = clock::Instant::now();
    let elapsed = started.elapsed();
    assert!(elapsed < std::time::Duration::from_secs(10));

    clock::system_time()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
}

#[cfg(target_arch = "wasm32")]
mod worker_probe {
    use worker::{Context, Env, Request, Response, Result, event};

    #[event(fetch)]
    async fn fetch(request: Request, _env: Env, _context: Context) -> Result<Response> {
        match request.path().as_str() {
            "/legacy/instant" => {
                Response::ok(std::time::Instant::now().elapsed().as_millis().to_string())
            }
            "/legacy/system-time" => Response::ok(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_millis()
                    .to_string(),
            ),
            "/portable" => Response::ok(super::read_clocks().as_millis().to_string()),
            _ => Response::error("Unknown probe", 404),
        }
    }
}

#[cfg(test)]
#[test]
fn portable_clocks_read_the_native_clock() {
    use std::time::{SystemTime, UNIX_EPOCH};

    let before = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let current = read_clocks();
    let after = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();

    assert!((before..=after).contains(&current));
}
