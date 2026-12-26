struct Text
{
    title: &'static str,
    greeting: &'static str,
    today: &'static str,
    new_phase: &'static str,
    counts: [&'static str; 4],
    training: &'static str,
    links: [&'static str; 3],
    account: &'static str,
    settings: [&'static str; 3],
    weight: &'static str,
    unset: &'static str,
    save: &'static str,
    hint: &'static str,
}

fn text(page: &super::Page) -> Text
{
    if page.english
    {
        Text {
            title: "Train Record",
            greeting: "Welcome back, ",
            today: "Today’s workout",
            new_phase: "Create a phase",
            counts: ["Active phases", "Exercises", "Templates", "Plans"],
            training: "Training",
            links: ["Training phases", "Exercise library", "Training history"],
            account: "Account",
            settings: ["Users", "Backup", "Sign out"],
            weight: "Body weight (kg)",
            unset: "Not set",
            save: "Save",
            hint: "Used to calculate the load for assisted exercises.",
        }
    }
    else
    {
        Text {
            title: "训练记录系统",
            greeting: "欢迎回来，",
            today: "今日训练",
            new_phase: "创建训练阶段",
            counts: ["进行中阶段", "训练动作", "训练模板", "训练计划"],
            training: "训练管理",
            links: ["训练阶段", "动作库", "历史回顾"],
            account: "账户",
            settings: ["用户管理", "数据备份", "登出"],
            weight: "我的体重 (kg)",
            unset: "未设置",
            save: "保存",
            hint: "用于支撑类动作，记录时自动换算负重。",
        }
    }
}

pub fn render(
    page: &super::Page,
    user: &crate::models::User,
    phase: Option<&crate::models::Phase>,
    counts: [i64; 4],
) -> String
{
    let copy = text(page);
    let [users, backup, logout] = copy.settings;
    let [phases, library, history] = copy.links;
    let [active, exercises, templates, plans] = copy.counts;
    let [phase_count, exercise_count, template_count, plan_count] = counts;
    let shortcuts = std::fmt::from_fn(|f| match phase
    {
        Some(phase) => write!(
            f,
            r#"<a href="/phases/{id}/plans">{plans}</a>
               <a href="/phases/{id}/templates">{templates}</a>"#,
            id = phase.id,
        ),
        None => write!(f, r#"<a href="/phases/new">{}</a>"#, copy.new_phase),
    });
    let admin = std::fmt::from_fn(|f| {
        if user.is_admin
        {
            write!(
                f,
                r#"<a href="/admin/users">{users}</a><a href="/admin/backup">{backup}</a>"#
            )?;
        }
        Ok(())
    });
    let weight = std::fmt::from_fn(|f| match user.body_weight
    {
        Some(value) => write!(f, "{value}"),
        None => Ok(()),
    });
    format!(
        r#"{head}
        <main class="dashboard">
            <section class="hero">
                <div>
                    <p>{greeting}{username}</p>
                    <h1>{name}</h1>
                    <div class="actions">
                        <a class="primary" href="/today">{today}{arrow}</a>
                        {shortcuts}
                    </div>
                </div>
                <div class="art" aria-hidden="true">{art}</div>
            </section>
            <dl class="metrics panel">
                <div><dt>{active}</dt><dd>{phase_count}</dd></div>
                <div><dt>{exercises}</dt><dd>{exercise_count}</dd></div>
                <div><dt>{templates}</dt><dd>{template_count}</dd></div>
                <div><dt>{plans}</dt><dd>{plan_count}</dd></div>
            </dl>
            <div class="split">
                <section class="panel shortcuts">
                    <h2>{training}</h2>
                    <a href="/phases">{train_icon}{phases}{arrow}</a>
                    <a href="/exercises">{library_icon}{library}{arrow}</a>
                    <a href="/history">{calendar_icon}{history}{arrow}</a>
                </section>
                <section class="panel account">
                    <h2>{account}</h2>
                    <form method="post" action="/profile/weight">
                        <label for="weight">{label}</label>
                        <input id="weight" name="weight" type="number" step="0.5"
                               inputmode="decimal" value="{weight}" placeholder="{unset}">
                        <button type="submit">{save}</button>
                    </form>
                    <p>{hint}</p>
                    <div class="actions">{admin}
                        <form method="post" action="/logout"><button type="submit">{logout}</button></form>
                    </div>
                </section>
            </div>
        </main>"#,
        head = page.start(copy.title),
        name = super::escape(phase.map_or(copy.title, |phase| &phase.name)),
        username = super::escape(&user.username),
        greeting = copy.greeting,
        today = copy.today,
        training = copy.training,
        account = copy.account,
        label = copy.weight,
        unset = copy.unset,
        save = copy.save,
        hint = copy.hint,
        arrow = super::ARROW,
        art = super::DUMBBELL,
        train_icon = include_str!("../../../client/assets/icons/train.svg"),
        library_icon = include_str!("../../../client/assets/icons/library.svg"),
        calendar_icon = include_str!("../../../client/assets/icons/calendar.svg"),
    )
}
