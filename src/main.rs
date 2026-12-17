#[cfg(target_arch = "wasm32")]
fn register_graph_preview() {
    use wasm_bindgen::prelude::*;

    let cb = Closure::<dyn Fn(String, String) -> JsValue>::new(
        |kind: String, reference: String| -> JsValue {
            let hadith = kind == "hadis";
            let found =
                hadits_quran::quran_store::preview_cached(hadith, &reference).or_else(|| {
                    if hadith {
                        hadits_quran::hadith_store::preview_cached(&reference)
                    } else {
                        None
                    }
                });
            match found {
                Some((label, text)) => {
                    let obj = js_sys::Object::new();
                    let _ = js_sys::Reflect::set(&obj, &"label".into(), &label.into());
                    let _ = js_sys::Reflect::set(&obj, &"text".into(), &text.into());
                    obj.into()
                }
                None => JsValue::NULL,
            }
        },
    );
    if let Some(window) = web_sys::window() {
        let _ = js_sys::Reflect::set(
            &window,
            &"__haditsGraphPreview".into(),
            cb.as_ref().unchecked_ref(),
        );
    }
    cb.forget();
}

fn main() {
    console_error_panic_hook::set_once();
    #[cfg(target_arch = "wasm32")]
    register_graph_preview();
    leptos::mount::mount_to_body(hadits_quran::App);
}
