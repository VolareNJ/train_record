#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = trainRecordMotionAllowed)]
    fn motion_allowed() -> bool;
}

#[derive(Default)]
pub struct Entrance
{
    start: Option<iced::time::Instant>,
    pub progress: f32,
}

impl Entrance
{
    pub fn update(
        &mut self,
        event: &iced::Event,
        reduce: bool,
        duration_ms: u64,
    ) -> Option<iced::widget::canvas::Action<crate::app::Message>>
    {
        let iced::Event::Window(iced::window::Event::RedrawRequested(now)) = event
        else
        {
            return None;
        };
        if self.progress >= 1.0
        {
            return None;
        }
        #[cfg(target_arch = "wasm32")]
        let reduce = reduce || !motion_allowed();
        if reduce
        {
            self.progress = 1.0;
            return None;
        }
        let start = *self.start.get_or_insert(*now);
        let elapsed = now.saturating_duration_since(start);
        let duration = iced::time::Duration::from_millis(duration_ms);
        self.progress = (elapsed.as_secs_f32() / duration.as_secs_f32()).min(1.0);
        (elapsed < duration).then(|| {
            iced::widget::canvas::Action::request_redraw_at(
                (*now + iced::time::Duration::from_millis(16)).min(start + duration),
            )
        })
    }

    pub fn eased(&self) -> f32
    {
        1.0 - (1.0 - self.progress).powi(3)
    }
}

#[cfg(test)]
mod tests
{
    #[test]
    fn redraws_end_at_deadline_or_immediately_when_reduced()
    {
        let mut animation = super::Entrance::default();
        let start = iced::time::Instant::now();
        let frame = |ms| {
            iced::Event::Window(iced::window::Event::RedrawRequested(
                start + iced::time::Duration::from_millis(ms),
            ))
        };
        assert!(animation.update(&frame(0), false, 500).is_some());
        assert_eq!(animation.eased(), 0.0);
        assert!(animation.update(&frame(250), false, 500).is_some());
        assert_eq!(animation.eased(), 0.875);
        assert!(animation.update(&frame(500), false, 500).is_none());
        assert_eq!(animation.eased(), 1.0);
        assert!(animation.update(&frame(2000), false, 500).is_none());
        let mut reduced = super::Entrance::default();
        assert!(reduced.update(&frame(0), true, 500).is_none());
        assert_eq!(reduced.eased(), 1.0);
    }
}
