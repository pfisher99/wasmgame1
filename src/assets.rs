use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{window, Response};

pub async fn fetch_text(url: &str) -> Result<String, JsValue> {
    let window = window().ok_or_else(|| JsValue::from_str("window is not available"))?;
    let response_value = JsFuture::from(window.fetch_with_str(url)).await?;
    let response: Response = response_value.dyn_into()?;

    if !response.ok() {
        return Err(JsValue::from_str(&format!(
            "failed to fetch {url}: HTTP {}",
            response.status()
        )));
    }

    let text_js = JsFuture::from(response.text()?).await?;
    Ok(text_js.as_string().unwrap_or_default())
}

pub async fn fetch_bytes(url: &str) -> Result<Vec<u8>, JsValue> {
    let window = window().ok_or_else(|| JsValue::from_str("window is not available"))?;
    let response_value = JsFuture::from(window.fetch_with_str(url)).await?;
    let response: Response = response_value.dyn_into()?;

    if !response.ok() {
        return Err(JsValue::from_str(&format!(
            "failed to fetch {url}: HTTP {}",
            response.status()
        )));
    }

    let buffer = JsFuture::from(response.array_buffer()?).await?;
    let bytes = js_sys::Uint8Array::new(&buffer);
    let mut out = vec![0u8; bytes.length() as usize];
    bytes.copy_to(&mut out);
    Ok(out)
}
