mod alert_sound;
mod image_picker;
mod key_image;
mod key_style;
#[cfg(feature = "toggl")]
mod toggl_today;

use key_style::StreamDeckKey;
use macropad_time_tracker_openaction::TimerAction;
use openaction::OpenActionResult;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() == 2 && args[1] == "--print-manifest" {
        print_manifest()?;
        return Ok(());
    }
    if !["-port", "-pluginuuid", "-registerevent", "-info"]
        .iter()
        .all(|flag| {
            args.windows(2)
                .any(|pair| pair[0].eq_ignore_ascii_case(flag))
        })
    {
        eprintln!("Launch this plugin from the Stream Deck app.");
        std::process::exit(1);
    }

    let action = TimerAction::new(StreamDeckKey);
    #[cfg(feature = "toggl")]
    let activity = tokio::sync::watch::Sender::new(());
    #[cfg(feature = "toggl")]
    let action = action.with_activity(activity.clone());
    openaction::register_action(action.clone()).await;
    #[cfg(feature = "toggl")]
    let toggl = {
        let provider = macropad_time_tracker_toggl::TogglTracker::new(read_toggl_token)?;
        let timer = TimerAction::with_provider(key_style::TogglKey, provider)
            .with_activity(activity.clone());
        openaction::register_action(timer.clone()).await;
        let provider = macropad_time_tracker_toggl::TogglTracker::new(read_toggl_token)?;
        openaction::register_action(toggl_today::TogglToday::new(provider, activity)).await;
        timer
    };

    let refresh = async {
        #[cfg(feature = "toggl")]
        return tokio::select! {
            result = action.refresh_keys() => result,
            result = toggl.refresh_keys() => result,
        };
        #[cfg(not(feature = "toggl"))]
        action.refresh_keys().await
    };
    let result = tokio::select! {
        result = openaction::run(args) => result,
        result = refresh => result,
    };
    Ok(result?)
}

fn print_manifest() -> OpenActionResult<()> {
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../bundle/manifest.json"))?;
    #[cfg(feature = "toggl")]
    let manifest = {
        let mut manifest = manifest;
        let actions = manifest["Actions"]
            .as_array_mut()
            .expect("manifest actions");
        actions.push(serde_json::from_str(include_str!("toggl-action.json"))?);
        actions.push(serde_json::from_str(include_str!("toggl-today.json"))?);
        manifest
    };
    println!("{}", serde_json::to_string_pretty(&manifest)?);
    Ok(())
}

#[cfg(feature = "toggl")]
fn read_toggl_token() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let token = security_framework::passwords::get_generic_password(
            "io.github.chriamue.macropad-time-tracker.toggl",
            "api-token",
        )
        .ok()?;
        String::from_utf8(token)
            .ok()
            .map(|token| token.trim().to_owned())
    }
    #[cfg(not(target_os = "macos"))]
    None
}
