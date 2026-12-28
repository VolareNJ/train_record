pub mod admin;
pub mod backup;
pub mod day;
pub mod exercise_form;
pub mod history;
pub mod library;
pub mod login;
pub mod phase_form;
pub mod phases;
pub mod plan_form;
pub mod plans;
pub mod record;
pub mod settings;
pub mod stats;
pub mod template_form;
pub mod templates;
pub mod today;

#[derive(Debug, Clone, Default)]
pub struct Fetch(Option<iced::task::Handle>);

impl Fetch
{
    pub fn start(
        &mut self,
        task: iced::Task<crate::app::Message>,
    ) -> iced::Task<crate::app::Message>
    {
        let (task, handle) = task.abortable();
        self.0 = Some(handle.abort_on_drop());
        task
    }

    pub fn finish(&mut self)
    {
        self.0 = None;
    }

    pub fn pending(&self) -> bool
    {
        self.0.is_some()
    }
}

#[cfg(test)]
mod tests
{
    #[test]
    fn start_cancels_replaced_request()
    {
        let (_task, previous) = iced::Task::done(()).abortable();
        let mut fetch = super::Fetch(Some(previous.clone().abort_on_drop()));
        let _ = fetch.start(iced::Task::done(crate::app::Message::LoggedOut(Ok(()))));
        assert!(previous.is_aborted());
        assert!(fetch.pending());
    }

    #[test]
    fn drop_cancels_pending_request()
    {
        let (_task, handle) = iced::Task::done(()).abortable();
        let fetch = super::Fetch(Some(handle.clone().abort_on_drop()));
        assert!(fetch.pending());
        drop(fetch);
        assert!(handle.is_aborted());
    }
}
