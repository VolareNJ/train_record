#[derive(Debug, Clone, Default)]
pub enum State
{
    #[default]
    Idle,
    Confirm,
    Uploading,
    Restored,
    Failed(String),
}

#[derive(Debug, Clone)]
pub enum Message
{
    Confirm,
    Cancel,
    Upload,
    Uploaded(Result<bool, String>),
}

pub fn update(app: &mut crate::app::App, message: Message) -> iced::Task<crate::app::Message>
{
    match (&app.backup, message)
    {
        (State::Confirm, Message::Upload) =>
        {
            app.backup = State::Uploading;
            return iced::Task::perform(crate::platform::upload_backup(), |result| {
                crate::app::Message::Backup(Message::Uploaded(result))
            });
        },
        (State::Uploading, Message::Uploaded(result)) =>
        {
            app.backup = match result
            {
                Ok(true) => State::Restored,
                Ok(false) => State::Idle,
                Err(error) => State::Failed(error),
            };
        },
        (State::Idle | State::Failed(_), Message::Confirm) => app.backup = State::Confirm,
        (State::Confirm, Message::Cancel) => app.backup = State::Idle,
        _ =>
        {},
    }
    iced::Task::none()
}

pub fn view(app: &crate::app::App) -> crate::ui::El<'_>
{
    let text = crate::copy::admin::text(app.lang);
    let base = app.api.base_url().trim_end_matches('/');
    let send = crate::app::Message::Backup;
    let mut content = iced::widget::column![].spacing(12);
    content = content.push(crate::ui::card(
        iced::widget::column![
            crate::ui::wide_secondary_button(
                text.download_db,
                crate::app::Message::OpenUrl(format!("{base}/api/v1/admin/backup/download")),
            ),
            crate::ui::action_row([
                crate::ui::wide_secondary_button(
                    text.export_csv,
                    crate::app::Message::OpenUrl(format!(
                        "{base}/api/v1/admin/backup/export?format=csv"
                    )),
                ),
                crate::ui::wide_secondary_button(
                    text.export_json,
                    crate::app::Message::OpenUrl(format!(
                        "{base}/api/v1/admin/backup/export?format=json"
                    )),
                ),
            ]),
            crate::ui::muted(text.backup_hint),
        ]
        .spacing(10),
    ));
    if cfg!(target_arch = "wasm32")
    {
        let mut restore = iced::widget::column![crate::ui::muted(text.restore_hint)].spacing(12);
        restore = match &app.backup
        {
            State::Confirm => restore
                .push(
                    iced::widget::text(text.restore_prompt)
                        .size(15)
                        .color(crate::style::WARN),
                )
                .push(crate::ui::action_row([
                    crate::ui::secondary_button(text.cancel, send(Message::Cancel)),
                    crate::ui::danger_button(text.select_file, send(Message::Upload)),
                ])),
            State::Uploading => restore.push(crate::ui::loading(text.restoring)),
            State::Restored => restore.push(
                iced::widget::text(text.restored)
                    .size(15)
                    .color(crate::style::SUCCESS),
            ),
            State::Idle | State::Failed(_) =>
            {
                if let State::Failed(error) = &app.backup
                {
                    restore = restore.push(
                        iced::widget::text(
                            if error.is_empty()
                            {
                                text.restore_failed
                            }
                            else
                            {
                                error
                            },
                        )
                        .size(14)
                        .color(crate::style::DANGER),
                    );
                }
                restore.push(crate::ui::centered(crate::ui::danger_outline_button(
                    text.upload_db,
                    send(Message::Confirm),
                )))
            },
        };
        content = content.push(crate::ui::card(restore));
    }
    crate::ui::detail_page(
        app,
        text.backup_title,
        crate::app::Nav::Home(crate::app::Tab::Dashboard),
        content.into(),
    )
}
