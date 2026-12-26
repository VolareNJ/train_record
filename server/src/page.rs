pub mod home;

pub const DUMBBELL: &str = include_str!("../../client/assets/dumbbell.svg");
pub const ARROW: &str = include_str!("../../client/assets/icons/go.svg");

pub fn escape(value: &str) -> impl std::fmt::Display
{
    askama::filters::escape(value, askama::filters::Html).unwrap()
}

pub struct Page
{
    pub english: bool,
    section: &'static str,
}

impl axum::extract::FromRequestParts<crate::AppState> for Page
{
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _: &crate::AppState,
    ) -> Result<Self, Self::Rejection>
    {
        let english = parts
            .headers
            .get(axum::http::header::ACCEPT_LANGUAGE)
            .and_then(|header| header.to_str().ok())
            .and_then(|value| value.split(['-', ',', ';']).next())
            .is_some_and(|lang| lang.eq_ignore_ascii_case("en"));
        let path = parts.uri.path();
        let section = match path.split('/').nth(1)
        {
            Some("login") => "/login",
            Some("today") => "/today",
            Some("plans") if path.contains("/record/") => "/today",
            Some("phases" | "plans" | "templates") => "/phases",
            Some("exercises") if !path.ends_with("/stats") => "/exercises",
            Some("history" | "exercises") => "/history",
            _ => "/",
        };
        Ok(Self { english, section })
    }
}

impl Page
{
    fn nav_text(&self) -> [&'static str; 5]
    {
        if self.english
        {
            ["Home", "Today", "Training", "Exercises", "History"]
        }
        else
        {
            ["首页", "今日", "训练", "动作", "历史"]
        }
    }

    pub fn head(&self, title: &str) -> impl std::fmt::Display
    {
        let lang = if self.english { "en" } else { "zh-CN" };
        std::fmt::from_fn(move |f| {
            write!(
                f,
                r##"<!doctype html><html lang="{lang}"><head>
                <meta charset="UTF-8">
                <meta name="viewport" content="width=device-width, initial-scale=1.0">
                <meta name="theme-color" content="#111614">
                <title>{title}</title>
                <link rel="stylesheet" href="/static/style.css">
                <link rel="manifest" href="/static/manifest.json">
                <script>
                    if ('serviceWorker' in navigator) navigator.serviceWorker.register('/sw.js');
                </script>
                </head>"##,
            )
        })
    }

    pub fn nav(&self) -> impl std::fmt::Display
    {
        std::fmt::from_fn(|f| {
            write!(
                f,
                r#"<header class="masthead"><div>
                <a class="brand" href="/">{mark}TRAIN RECORD</a>"#,
                mark = include_str!("../../client/assets/mark.svg"),
            )?;
            if self.section != "/login"
            {
                f.write_str("<nav>")?;
                for ((href, icon), label) in [
                    ("/", include_str!("../../client/assets/icons/today.svg")),
                    (
                        "/today",
                        include_str!("../../client/assets/icons/train.svg"),
                    ),
                    (
                        "/phases",
                        include_str!("../../client/assets/icons/chart.svg"),
                    ),
                    (
                        "/exercises",
                        include_str!("../../client/assets/icons/library.svg"),
                    ),
                    (
                        "/history",
                        include_str!("../../client/assets/icons/calendar.svg"),
                    ),
                ]
                .into_iter()
                .zip(self.nav_text())
                {
                    let current = if self.section == href
                    {
                        r#" aria-current="page""#
                    }
                    else
                    {
                        ""
                    };
                    write!(f, r#"<a href="{href}"{current}>{icon}{label}</a>"#)?;
                }
                f.write_str("</nav>")?;
            }
            write!(
                f,
                r#"<a class="app-link" href="/static/app/">WASM {ARROW}</a></div></header>"#
            )
        })
    }

    pub fn start(&self, title: &str) -> impl std::fmt::Display
    {
        std::fmt::from_fn(move |f| write!(f, "{}<body>{}", self.head(title), self.nav()))
    }
}
