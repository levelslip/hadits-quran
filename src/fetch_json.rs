use serde::de::DeserializeOwned;
use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;
use std::task::{Context, Poll, Waker};

#[cfg(target_arch = "wasm32")]
async fn fetch_text(url: &str) -> Result<String, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{Request, RequestInit, RequestMode, Response};

    let opts = RequestInit::new();
    opts.set_method("GET");
    opts.set_mode(RequestMode::SameOrigin);
    let request = Request::new_with_str_and_init(url, &opts)
        .map_err(|e| format!("gagal membuat request {url}: {e:?}"))?;
    let window = web_sys::window().ok_or_else(|| "window browser tidak tersedia".to_owned())?;
    let resp_val = JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|e| format!("gagal mengunduh {url}: {e:?}"))?;
    let resp: Response = resp_val
        .dyn_into()
        .map_err(|_| format!("respons {url} tidak valid"))?;
    if !resp.ok() {
        return Err(format!("gagal memuat {url}: HTTP {}", resp.status()));
    }
    let text_promise = resp
        .text()
        .map_err(|e| format!("gagal membaca body {url}: {e:?}"))?;
    let text_val = JsFuture::from(text_promise)
        .await
        .map_err(|e| format!("gagal decode teks {url}: {e:?}"))?;
    text_val
        .as_string()
        .ok_or_else(|| format!("isi {url} bukan teks UTF-8"))
}

#[cfg(not(target_arch = "wasm32"))]
async fn fetch_text(url: &str) -> Result<String, String> {
    let rel = url.trim_start_matches('/');
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    std::fs::read_to_string(&path).map_err(|e| format!("gagal membaca {}: {e}", path.display()))
}

enum CacheState<T: 'static> {
    Empty,
    Loading(Vec<Waker>),
    Ready(&'static T),
}

pub(crate) struct AsyncStore<T: 'static> {
    url: &'static str,
    state: Mutex<CacheState<T>>,
}

impl<T: 'static> AsyncStore<T> {
    pub const fn new(url: &'static str) -> Self {
        Self {
            url,
            state: Mutex::new(CacheState::Empty),
        }
    }

    pub fn try_get(&self) -> Option<&'static T> {
        let guard = self.state.lock().ok()?;
        match &*guard {
            CacheState::Ready(v) => Some(*v),
            _ => None,
        }
    }

    pub async fn get_or_load<P>(
        &'static self,
        build: fn(P) -> Result<T, String>,
    ) -> Result<&'static T, String>
    where
        P: DeserializeOwned + 'static,
    {
        if let Some(v) = self.try_get() {
            return Ok(v);
        }
        let should_fetch = {
            let mut st = self
                .state
                .lock()
                .map_err(|_| "lock cache rusak".to_owned())?;
            match &*st {
                CacheState::Ready(v) => return Ok(*v),
                CacheState::Loading(_) => false,
                CacheState::Empty => {
                    *st = CacheState::Loading(Vec::new());
                    true
                }
            }
        };
        if !should_fetch {
            return WaitReady { store: self }.await;
        }
        let result = match fetch_text(self.url).await {
            Ok(text) => match serde_json::from_str::<P>(&text) {
                Ok(parsed) => build(parsed),
                Err(e) => Err(format!("gagal parsing JSON {}: {e}", self.url)),
            },
            Err(e) => Err(e),
        };
        match result {
            Ok(value) => {
                let leaked: &'static T = Box::leak(Box::new(value));
                let wakers = {
                    let mut st = self
                        .state
                        .lock()
                        .map_err(|_| "lock cache rusak".to_owned())?;
                    match std::mem::replace(&mut *st, CacheState::Ready(leaked)) {
                        CacheState::Loading(wakers) => wakers,
                        _ => Vec::new(),
                    }
                };
                for waker in wakers {
                    waker.wake();
                }
                Ok(leaked)
            }
            Err(err) => {
                let wakers = {
                    let mut st = self
                        .state
                        .lock()
                        .map_err(|_| "lock cache rusak".to_owned())?;
                    match std::mem::replace(&mut *st, CacheState::Empty) {
                        CacheState::Loading(wakers) => wakers,
                        _ => Vec::new(),
                    }
                };
                for waker in wakers {
                    waker.wake();
                }
                Err(err)
            }
        }
    }
}

struct WaitReady<T: 'static> {
    store: &'static AsyncStore<T>,
}

impl<T: 'static> Future for WaitReady<T> {
    type Output = Result<&'static T, String>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let Ok(mut st) = self.store.state.lock() else {
            return Poll::Ready(Err("lock cache rusak".to_owned()));
        };
        match &mut *st {
            CacheState::Ready(v) => Poll::Ready(Ok(*v)),
            CacheState::Loading(wakers) => {
                if !wakers.iter().any(|w| w.will_wake(cx.waker())) {
                    wakers.push(cx.waker().clone());
                }
                Poll::Pending
            }
            CacheState::Empty => Poll::Ready(Err(format!(
                "gagal memuat {} (percobaan lain gagal)",
                self.store.url
            ))),
        }
    }
}
