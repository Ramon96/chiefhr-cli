use headless_chrome::{Browser, LaunchOptions};
use std::error::Error;
use std::fs;
use std::path::PathBuf;

// 1. Where do we save the token? (~/.chief-token)
fn get_token_path() -> PathBuf {
    let mut path = dirs::home_dir().expect("Could not find home directory");
    path.push(".chief-token");
    path
}

// 2. Where do we save the Browser Profile? (~/.chief-browser-profile)
// This creates a permanent folder so Chrome remembers your passwords!
fn get_browser_profile_path() -> PathBuf {
    let mut path = dirs::home_dir().expect("Could not find home directory");
    path.push(".chief-browser-profile");
    // Ensure the folder exists
    if !path.exists() {
        let _ = fs::create_dir_all(&path);
    }
    path
}

// 3. Try to load the token from disk
pub fn get_stored_token() -> Option<String> {
    let path = get_token_path();
    if path.exists() {
        fs::read_to_string(path).ok().map(|s| s.trim().to_string())
    } else {
        None
    }
}

// 4. Save the token to disk
fn save_token(token: &str) -> Result<(), Box<dyn Error>> {
    let path = get_token_path();
    fs::write(path, token)?;
    println!("💾 Session saved to disk.");
    Ok(())
}

// 5. Interactive Login with Memory 🧠
pub fn login_interactively(domain: &str) -> Result<String, Box<dyn Error>> {
    println!("🚀 Launching Login Window...");
    println!("💡 TIP: You can let Chrome save your password in this window!");

    // We use a custom profile directory so Chrome remembers you
    let profile_path = get_browser_profile_path();

    let browser = Browser::new(LaunchOptions {
        headless: false,
        // ✅ Persist the user data (Passwords, Cache, etc.)
        user_data_dir: Some(profile_path),
        ..Default::default()
    })?;

    // We create a new tab manually (Address bar will be visible now)
    let tab = browser.new_tab()?;
    let url = format!("https://{}/api/auth/signin", domain);
    tab.navigate_to(&url)?;

    println!("\n⚠️  ACTION REQUIRED ⚠️");
    println!("1. Log in inside the window.");
    println!("2. If Chrome asks to 'Save Password', say YES.");
    println!("3. When you see the Dashboard, come back here and PRESS [ENTER].");

    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;

    println!("📸 Capturing session...");
    let cookies = tab.get_cookies()?;

    let base_name = "__Secure-next-auth.session-token";
    let mut session_cookies: Vec<String> = Vec::new();

    for cookie in cookies {
        if cookie.name.starts_with(base_name) {
            session_cookies.push(format!("{}={}", cookie.name, cookie.value));
        }
    }

    if session_cookies.is_empty() {
        return Err("❌ No session cookies found. Did you finish logging in?".into());
    }

    let final_token = session_cookies.join("; ");
    save_token(&final_token)?;

    Ok(final_token)
}
