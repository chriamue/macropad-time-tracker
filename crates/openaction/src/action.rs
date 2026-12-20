use std::{
    collections::HashMap,
    convert::Infallible,
    sync::Arc,
    time::{Duration, SystemTime},
};

use macropad_time_tracker_core::{EntryId, ProjectId, TrackingEffect, TrackingProvider};
use openaction::{Action, Instance, OpenActionResult, async_trait, get_instance};
use serde_json::{Value, json};
use tokio::{sync::Mutex, time};

use crate::{KeyStyle, TimerSettings, timer_key::TimerKey};

/// A focus timer action for an OpenAction-compatible keypad.
pub struct TimerAction<S, P = LocalTracking> {
    style: S,
    provider: Arc<P>,
    keys: Arc<Mutex<HashMap<String, TimerKey>>>,
}

pub struct LocalTracking;

impl TrackingProvider for LocalTracking {
    type Error = Infallible;

    async fn start(
        &self,
        project: ProjectId,
        _: String,
        _: SystemTime,
    ) -> Result<EntryId, Self::Error> {
        Ok(EntryId(project.0))
    }

    async fn stop(&self, _: &EntryId) -> Result<(), Self::Error> {
        Ok(())
    }
}

impl<S: Clone, P> Clone for TimerAction<S, P> {
    fn clone(&self) -> Self {
        Self {
            style: self.style.clone(),
            provider: Arc::clone(&self.provider),
            keys: Arc::clone(&self.keys),
        }
    }
}

#[async_trait]
impl<S: KeyStyle, P: TrackingProvider> Action for TimerAction<S, P> {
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
        if let Some(effect) = key.press(now, &instance.instance_id, settings) {
            let description = settings
                .focus_title
                .clone()
                .unwrap_or_else(|| "Focus".into());
            self.dispatch(&instance.instance_id, effect, description, now);
        }
        key.render(instance, &self.style, now).await
    }
}

impl<S: KeyStyle> TimerAction<S> {
    pub fn new(style: S) -> Self {
        Self::with_provider(style, LocalTracking)
    }
}

impl<S: KeyStyle, P: TrackingProvider> TimerAction<S, P> {
    pub fn with_provider(style: S, provider: P) -> Self {
        Self {
            style,
            provider: Arc::new(provider),
            keys: Arc::default(),
        }
    }

    fn dispatch(&self, key_id: &str, effect: TrackingEffect, description: String, now: SystemTime) {
        let keys = Arc::clone(&self.keys);
        let provider = Arc::clone(&self.provider);
        let key_id = key_id.to_owned();
        tokio::spawn(async move {
            match effect {
                TrackingEffect::Start(project) => {
                    let result = provider.start(project, description, now).await;
                    if let Err(error) = &result {
                        eprintln!("Could not start tracking: {error}");
                    }
                    if let Some(key) = keys.lock().await.get_mut(&key_id) {
                        key.confirm_start(result.ok(), now);
                    }
                }
                TrackingEffect::Stop(entry) => {
                    let result = provider.stop(&entry).await;
                    if let Err(error) = &result {
                        eprintln!("Could not stop tracking: {error}");
                    }
                    if let Some(key) = keys.lock().await.get_mut(&key_id) {
                        key.confirm_stop(entry, result.is_ok());
                    }
                }
            }
        });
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
                if let Some(effect) = key.advance(now) {
                    self.dispatch(id, effect, String::new(), now);
                }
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
