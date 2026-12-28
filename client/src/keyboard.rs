#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind
{
    Text,
    Password,
    Integer,
    Decimal,
    Username,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = trainRecordInputMode)]
    fn input_mode(kind: u8, focused: bool, hovered: bool, label: &str);
    #[wasm_bindgen(js_name = trainRecordInputY)]
    fn input_y() -> f32;
    #[wasm_bindgen(js_name = trainRecordClearInput)]
    pub fn clear_input();
    #[wasm_bindgen(js_name = trainRecordFocusInput)]
    pub fn focus_input(kind: u8);
}

pub fn appearance(
    kind: Kind,
    label: &str,
) -> impl Fn(&iced::Theme, iced::widget::text_input::Status) -> iced::widget::text_input::Style + '_
{
    move |theme, status| {
        #[cfg(target_arch = "wasm32")]
        match status
        {
            iced::widget::text_input::Status::Focused { is_hovered } =>
            {
                input_mode(kind as u8, true, is_hovered, label);
            },
            iced::widget::text_input::Status::Hovered => input_mode(kind as u8, false, true, ""),
            _ =>
            {},
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (kind, label);
        crate::style::text_input(theme, status)
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn lift(previous: iced::Size, current: iced::Size, y: f32) -> f32
{
    if (previous.width - current.width).abs() > 1.0 || y <= 0.0
    {
        return 0.0;
    }
    let safe_bottom = |height: f32| (height - 126.0).max(96.0);
    (y.min(safe_bottom(previous.height)) - safe_bottom(current.height)).max(0.0)
}

#[cfg(target_arch = "wasm32")]
pub fn adjust(previous: iced::Size, current: iced::Size) -> iced::Task<crate::app::Message>
{
    if (previous.width - current.width).abs() > 1.0 && input_y() > 0.0
    {
        clear_input();
        return iced::Task::none();
    }
    if current.height < previous.height
    {
        let y = lift(previous, current, input_y());
        if y > 0.0
        {
            return iced::widget::operation::scroll_by(
                crate::ui::PAGE_SCROLL,
                iced::widget::operation::AbsoluteOffset { x: 0.0, y },
            );
        }
    }
    iced::Task::none()
}

#[cfg(test)]
mod tests
{
    #[test]
    fn keyboard_scroll_only_reveals_obscured_fields()
    {
        let full = iced::Size::new(390.0, 844.0);
        let halfway = iced::Size::new(390.0, 610.0);
        let small = iced::Size::new(390.0, 420.0);
        let landscape = iced::Size::new(844.0, 390.0);
        assert_eq!(super::lift(full, small, 0.0), 0.0);
        assert_eq!(super::lift(full, small, 180.0), 0.0);
        assert_eq!(super::lift(full, landscape, 550.0), 0.0);
        assert_eq!(super::lift(small, full, 550.0), 0.0);
        assert_eq!(super::lift(full, small, 550.0), 256.0);
        assert_eq!(
            super::lift(full, halfway, 550.0) + super::lift(halfway, small, 550.0),
            super::lift(full, small, 550.0),
        );
    }
}
