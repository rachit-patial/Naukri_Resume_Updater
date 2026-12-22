# Naukri Resume Updater

Automates signing into Naukri.com and re-uploading a resume using Rust (`tokio` and `thirtyfour` `0.38.3`), with early login-error detection and container-local screenshot capture.

## Overview

- Loads credentials from `.env` via `dotenvy` (use single quotes around `NAUKRI_PASSWORD` if it contains `$` so variable expansion does not truncate it).
- Configures Chrome / ChromeDriver options to reduce automation signals (headed mode when needed, `--disable-blink-features=AutomationControlled`, excluding `enable-automation`, desktop `User-Agent`, and optional persistent profile reuse).
- Polls after login submission for either a redirect off `/nlogin/login` or inline error messages (including `.commonErrorMsg`), quitting the WebDriver session and exiting early on failure.
- Stores debug screenshots at a fixed in-container path (`/app/screenshots`) without volume mounts.

## Prerequisites

- Rust toolchain (`cargo`, `rustc`) with `tokio` and `thirtyfour = "0.38.3"`
- Chrome / Chromium and a matching `chromedriver` binary
- A `.env` file in the project root:

```dotenv
NAUKRI_EMAIL="your-email@example.com"
NAUKRI_PASSWORD='your$password$here'
```

## Running Locally

1. Start `chromedriver` on port `9515`:

   ```bash
   chromedriver --port=9515
   ```

2. Unset any stale exported `NAUKRI_PASSWORD` in the shell if needed, then run:

   ```bash
   unset NAUKRI_PASSWORD
   cargo run
   ```
