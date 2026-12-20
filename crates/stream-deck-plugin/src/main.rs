mod image_picker;
mod key_image;
mod key_style;

use key_style::StreamDeckKey;
use macropad_time_tracker_openaction::TimerAction;
use openaction::OpenActionResult;

#[tokio::main(flavor = "current_thread")]
async fn main() -> OpenActionResult<()> {
    let args: Vec<_> = std::env::args().collect();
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
    openaction::register_action(action.clone()).await;
    tokio::select! {
        result = openaction::run(args) => result,
        result = action.refresh_keys() => result,
    }
}
