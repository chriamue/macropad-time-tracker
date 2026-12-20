use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, SystemTime},
};

use openaction::{Action, Instance, OpenActionResult, async_trait, get_instance};
use serde_json::{Value, json};
use tokio::{sync::Mutex, time};

use crate::{KeyStyle, TimerSettings, timer_key::TimerKey};

/// A local focus timer action for an OpenAction-compatible keypad.
#[derive(Clone)]
pub struct TimerAction<S> {
    style: S,
    keys: Arc<Mutex<HashMap<String, TimerKey>>>,
}

#[async_trait]
impl<S: KeyStyle> Action for TimerAction<S> {
    const UUID: &'static str = S::UUID;
    type Settings = TimerSettings;

    async fn will_appear(
        &self,
        instance: &Instance,
        settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        let mut keys = self.keys.lock().await;
        let key = keys.entry(instance.instance_id.clone()).or_default();
        key.invalidate_display();
        key.configure(&self.style, settings);
        key.render(instance, &self.style, SystemTime::now()).await
    }

    async fn did_receive_settings(
        &self,
        instance: &Instance,
        settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        let mut keys = self.keys.lock().await;
        if let Some(key) = keys.get_mut(&instance.instance_id) {
            key.configure(&self.style, settings);
            key.render(instance, &self.style, SystemTime::now()).await?;
        }
        Ok(())
    }

    async fn send_to_plugin(
        &self,
        instance: &Instance,
        _: &Self::Settings,
        payload: &Value,
    ) -> OpenActionResult<()> {
        let Some(request) = payload["chooseBackground"].as_str().map(str::to_owned) else {
            return Ok(());
        };
        let key_id = instance.instance_id.clone();
        tokio::spawn(async move {
            let result = tokio::task::spawn_blocking(S::choose_focus_background)
                .await
                .unwrap_or(Err("Could not open the image picker."));
            if let Some(instance) = get_instance(key_id).await {
                let response = match result {
                    Ok(image) => json!({ "chooseBackground": request, "image": image }),
                    Err(error) => json!({ "chooseBackground": request, "error": error }),
                };
                if let Err(error) = instance.send_to_property_inspector(response).await {
                    eprintln!("Could not send the background selection: {error}");
                }
            }
        });
        Ok(())
    }

    async fn key_down(
        &self,
        instance: &Instance,
        settings: &Self::Settings,
    ) -> OpenActionResult<()> {
        let mut keys = self.keys.lock().await;
        let key = keys.entry(instance.instance_id.clone()).or_default();
        let now = SystemTime::now();
        key.configure(&self.style, settings);
        key.press(now, &instance.instance_id, settings);
        key.render(instance, &self.style, now).await
    }
}

impl<S: KeyStyle> TimerAction<S> {
    pub fn new(style: S) -> Self {
        Self {
            style,
            keys: Arc::default(),
        }
    }

    /// Drives the timers and redraws visible keys alongside the OpenAction event loop.
    pub async fn refresh_keys(&self) -> OpenActionResult<()> {
        let mut refresh = time::interval(Duration::from_millis(100));
        refresh.set_missed_tick_behavior(time::MissedTickBehavior::Skip);
        loop {
            refresh.tick().await;
            let now = SystemTime::now();
            let mut keys = self.keys.lock().await;
            for (id, key) in keys.iter_mut() {
                key.advance(now, id);
                if let Some(instance) = get_instance(id.clone()).await {
                    key.render(&instance, &self.style, now).await?;
                } else {
                    key.invalidate_display();
                }
            }
            keys.retain(|_, key| !key.can_discard());
        }
    }
}
