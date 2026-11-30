use ferridriver::{
    Browser,
    browser_type::{chromium, firefox, webkit},
    options::LaunchOptions,
};
use std::{error::Error, path::Path};
use tokio::time::{Duration, timeout};

type SpikeResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

const FIXTURE: &str = r#"data:text/html,<!doctype html>
<meta charset="utf-8"><title>unhydrated</title>
<input id="value"><button id="submit"
onclick="document.title=document.getElementById('value').value">Apply</button>
<script>document.title='hydrated'</script>"#;

async fn observe(browser: &Browser) -> SpikeResult<usize> {
    let page = browser.page().await?;
    page.set_default_timeout(10_000);
    page.goto(FIXTURE).await?;
    let hydrated_title = page.title().await?;
    if hydrated_title != "hydrated" {
        return Err(format!("hydration did not run: title={hydrated_title:?}").into());
    }

    page.locator("#value").fill("wigolo-native").await?;
    page.locator("#submit").click().await?;
    let clicked_title = page.title().await?;
    if clicked_title != "wigolo-native" {
        return Err(format!("fill/click did not update the DOM: title={clicked_title:?}").into());
    }

    let png = page.screenshot().await?;
    if !png.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("screenshot is not a PNG".into());
    }
    Ok(png.len())
}

#[tokio::main]
async fn main() -> SpikeResult<()> {
    let mut args = std::env::args().skip(1);
    let engine = args
        .next()
        .ok_or("usage: wigolo-browser-spike <chromium|firefox|webkit> <executable>")?;
    let executable = args
        .next()
        .ok_or("an explicit browser executable is required; this spike never installs browsers")?;
    if args.next().is_some() {
        return Err("unexpected extra argument".into());
    }
    if !Path::new(&executable).is_file() {
        return Err(format!("browser executable does not exist: {executable}").into());
    }
    let factory = match engine.as_str() {
        "chromium" => chromium(),
        "firefox" => firefox(),
        "webkit" => webkit(),
        _ => return Err(format!("unsupported browser engine: {engine}").into()),
    };
    let browser = factory
        .launch(LaunchOptions {
            executable_path: Some(executable),
            headless: Some(true),
            timeout: Some(20_000),
            ..LaunchOptions::default()
        })
        .await?;

    let observed = timeout(Duration::from_secs(30), observe(&browser)).await;
    let closed = timeout(Duration::from_secs(10), browser.close()).await;
    let png_bytes = match observed {
        Ok(Ok(bytes)) => bytes,
        Ok(Err(error)) => {
            if !matches!(closed, Ok(Ok(()))) {
                eprintln!("browser cleanup also failed: {closed:?}");
            }
            return Err(error);
        }
        Err(error) => {
            if !matches!(closed, Ok(Ok(()))) {
                eprintln!("browser cleanup also failed: {closed:?}");
            }
            return Err(error.into());
        }
    };
    closed??;
    println!(
        "{engine}: hydration, fill, click, PNG screenshot and close passed ({png_bytes} PNG bytes)"
    );
    Ok(())
}
