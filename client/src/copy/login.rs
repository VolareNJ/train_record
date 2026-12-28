#[derive(Clone, Copy)]
pub struct Text
{
    pub title: &'static str,
    pub username: &'static str,
    pub password: &'static str,
    pub username_hint: &'static str,
    pub password_hint: &'static str,
    pub submit: &'static str,
    pub signing_in: &'static str,
    pub hint: &'static str,
    pub remember: &'static str,
    pub invalid: &'static str,
    pub logout_failed: &'static str,
}

pub fn text(lang: crate::i18n::Lang) -> Text
{
    match lang
    {
        crate::i18n::Lang::Zh => Text {
            title: "登录训练记录",
            username: "用户名",
            password: "密码",
            username_hint: "输入用户名",
            password_hint: "输入密码",
            submit: "登录",
            signing_in: "登录中",
            hint: "请用管理员所授账号登录",
            remember: "登录状态保留三十天",
            invalid: "用户名或密码有误",
            logout_failed: "未能确认退出，浏览器登录状态可能仍有效。",
        },
        crate::i18n::Lang::En => Text {
            title: "Sign in to Train Record",
            username: "Username",
            password: "Password",
            username_hint: "Enter your username",
            password_hint: "Enter your password",
            submit: "Sign in",
            signing_in: "Signing in",
            hint: "Use the account provided by your administrator.",
            remember: "Stay signed in for 30 days",
            invalid: "Incorrect username or password",
            logout_failed: "Sign-out could not be confirmed. Your browser session may still be active.",
        },
    }
}
