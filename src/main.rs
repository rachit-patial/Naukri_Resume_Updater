use std::env;
use std::path::Path;
use std::time::Duration;
use thirtyfour::prelude::*;

const SCREENSHOT_DIR: &str="/app/screenshot/";

#[tokio::main]
async fn main() -> WebDriverResult<()> {
    dotenvy::dotenv().ok();
    let email = env::var("NAUKRI_EMAIL").expect("Set NAUKRI_EMAIL");
    let password = env::var("NAUKRI_PASSWORD").expect("Set NAUKRI_PASSWORD");
    let resume_path = env::var("RESUME_PATH").expect("Set RESUME_PATH"); // Absolute path to PDF/DOCX

    let mut caps = DesiredCapabilities::chrome();
    // Comment out headless if you need to manually solve a CAPTCHA or enter an OTP on first run
    //caps.add_arg("--headless=new")?;
    caps.add_arg("--disable-gpu")?;
    caps.add_arg("--no-sandbox")?;
    caps.add_arg("--disable-blink-features=AutomationControlled")?;
    caps.add_arg("--user-agent=Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36");
    caps.add_arg("--window-size=1280,800")?;

    let driver = WebDriver::new("http://localhost:9515", caps).await?;

    // 1. Go to Naukri login page
    driver.goto("https://www.naukri.com/nlogin/login").await?;
    driver
        .set_implicit_wait_timeout(Duration::from_secs(10))
        .await?;

    //Adding a debug step here to check the login is working
    tokio::time::sleep(Duration::from_secs(3)).await;
    eprintln!("URL: {}", driver.current_url().await?);
    eprintln!("Title: {}", driver.title().await?);
    driver
        .screenshot(std::path::Path::new(
            "{SCREENSHOT_DIR}/naukri_login.png",
        ))
        .await?;

    // 2. Fill credentials and submit
    let email_input = driver.find(By::Id("usernameField")).await?;
    email_input.send_keys(&email).await?;

    let pass_input = driver.find(By::Id("passwordField")).await?;
    pass_input.send_keys(&password).await?;

    let login_btn = driver.find(By::Css("button[type='submit']")).await?;
    login_btn.click().await?;

    // Wait briefly for redirect after login
    let mut logged_in = false;
    let mut login_error: Option<String> = None;

    driver
        .set_implicit_wait_timeout(Duration::from_secs(0))
        .await?;

    for _ in 0..15 {
        tokio::time::sleep(Duration::from_secs(1)).await;

        // to validate if the login succeeded
        let url = driver.current_url().await?;
        if !url.as_str().contains("nlogin") {
            logged_in = true;
            break;
        }

        if let Ok(errs) = driver
            .find_all(By::Css(".commonErrorMsg, .server-err, .err-msg, .error-msg, .input-error"))
            .await
        {
            for el in errs {
                if let Ok(text) = el.text().await {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        login_error = Some(trimmed.to_string());
                        break;
                    }
                }
            }
        }

        if login_error.is_some() {
            break;
        }

        //tokio::time::sleep(Duration::from_secs(1)).await;
    }

    if let Some(err) = login_error {
        eprintln!("Login failed: {err}");
        driver.quit().await?;
        std::process::exit(1);
    }

    if !logged_in {
        driver
            .screenshot(Path::new(
                "{SCREENSHOT_DIR}/naukri_login_page.png",
            ))
            .await?;
        //panic!("still on login page after clicking submit - check the image");
        let debug = driver
    .execute(
        r#"
        const nodes = Array.from(document.querySelectorAll('div, span, p'))
            .filter(el => el.children.length === 0 && el.innerText.trim().length > 0)
            .map(el => ({ tag: el.tagName, cls: el.className, text: el.innerText.trim() }))
            .filter(x => /invalid|incorrect|wrong|error|otp|email|password|attempt|blocked|required/i.test(x.text));
        return nodes;
        "#,
        vec![],
    )
    .await?;
        eprintln!("Possible error nodes: {:#?}", debug.json());
    }
    tokio::time::sleep(Duration::from_secs(5)).await;

    driver
        .set_implicit_wait_timeout(Duration::from_secs(10))
        .await?;

    // 3. Navigate directly to the profile page
    driver
        .goto("https://www.naukri.com/mnjuser/profile")
        .await?;
    tokio::time::sleep(Duration::from_secs(3)).await;

    // 4. Locate the file input element and send the absolute file path
    // Note: Inspect the page if Naukri changes the input ID (commonly #attachCV)
    let file_input = driver.find(By::Css("input[type='file']#attachCV")).await?;
    let abs_path = Path::new(&resume_path)
        .canonicalize()
        .expect("Invalid resume path");
    file_input.send_keys(abs_path.to_str().unwrap()).await?;

    // Wait for upload confirmation
    tokio::time::sleep(Duration::from_secs(5)).await;
    println!("Resume uploaded successfully!");

    driver.quit().await?;
    Ok(())
}
