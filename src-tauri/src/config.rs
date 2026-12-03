use chrono::Datelike;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "d_interval")]
    pub interval_minutes: u64,
    #[serde(default = "d_true")]
    pub recording_enabled: bool,
    #[serde(default = "d_base_url")]
    pub model_base_url: String,
    #[serde(default = "d_model")]
    pub model_name: String,
    #[serde(default)]
    pub model_api_key: String,
    #[serde(default)]
    pub work_directions: Vec<String>,
    /// 日报生成模板（提示词）：大模型按此格式产出日报
    #[serde(default = "d_report_template")]
    pub report_template: String,
    /// 周报生成模板（提示词）
    #[serde(default = "d_weekly_template")]
    pub weekly_template: String,
    /// 周会复盘纪要（粘贴周会纪要文本，用于周报「本周感悟」章节）
    #[serde(default)]
    pub weekly_review_notes: String,
    /// 周会复盘纪要链接（每行一个：飞书文档/妙记链接，生成周报时自动解析）
    #[serde(default)]
    pub weekly_review_link: String,
    /// 历史日报/周报参考样本（知识沉淀）：供大模型学习写作风格与颗粒度
    #[serde(default)]
    pub reference_samples: String,
    #[serde(default = "d_true")]
    pub feishu_enabled: bool,
    #[serde(default = "d_token")]
    pub feishu_base_token: String,
    #[serde(default = "d_table")]
    pub feishu_table_id: String,
    #[serde(default = "d_dept")]
    pub feishu_dept: String,
    #[serde(default)]
    pub feishu_user_name: String,
    #[serde(default)]
    pub feishu_user_open_id: String,
    #[serde(default = "d_true")]
    pub feishu_auto_push_enabled: bool,
    #[serde(default = "d_hour")]
    pub feishu_push_hour: u32,
    #[serde(default = "d_minute")]
    pub feishu_push_minute: u32,
    /// 日报自动推送的星期几（1=周一 … 7=周日）。
    /// 默认周三~周日：周一/周二休息不推送；周日这一行只入表、不单独提醒，供当晚周报聚合。
    #[serde(default = "d_push_weekdays")]
    pub daily_push_weekdays: Vec<u32>,
    /// 飞书消息监听：把自己在飞书群/私聊里发的文本消息自动记录为「答疑支持」事件
    #[serde(default = "d_true")]
    pub im_listener_enabled: bool,
    /// 同一会话内多少分钟内合并成一条记录
    #[serde(default = "d_im_merge")]
    pub im_merge_minutes: u64,
    /// 会话名关键词（每行一个，命中才记录；留空=记录所有会话）
    #[serde(default)]
    pub im_chat_filter: String,
    /// 是否由 WorkLog 本地生成日报（带个人模板+知识沉淀），推送时直接带上
    #[serde(default = "d_true")]
    pub local_report_enabled: bool,
    /// 飞书知识库文档 token：每天日报归档追加到该文档（留空则不归档）
    #[serde(default)]
    pub knowledge_doc_token: String,
    #[serde(default = "d_true")]
    pub knowledge_archive_enabled: bool,
    /// 会议链接（每行一个：妙记 /minutes/ 链接或纪要 docx 链接），生成日报时自动拉取合并
    #[serde(default)]
    pub meeting_links: String,
    /// 手动补充的会议纪要文本（兜底）
    #[serde(default)]
    pub meeting_notes: String,
    /// 是否在生成日报时自动合并会议记录
    #[serde(default = "d_true")]
    pub meeting_auto_fetch: bool,
    /// 是否通过 VC 会议自动抓取当天纪要（vc+search → vc+detail → note+detail → docs）
    #[serde(default = "d_true")]
    pub meeting_auto_vc: bool,
    /// 不需要汇报的关键词（每行一个，命中则不落库）
    #[serde(default)]
    pub exclude_keywords: String,
}

fn d_interval() -> u64 { 3 }
fn d_true() -> bool { true }
fn d_base_url() -> String { "https://api.deepseek.com".into() }
fn d_model() -> String { "deepseek-v4-flash-vision-exp".into() }
fn d_token() -> String { "OIYSbZpouay8umsfte9c7KyBnye".into() }
fn d_table() -> String { "tbl0i1AAknL19gT8".into() }
fn d_dept() -> String { "转化".into() }
fn d_hour() -> u32 { 18 }
fn d_minute() -> u32 { 10 }
fn d_push_weekdays() -> Vec<u32> { vec![3, 4, 5, 6, 7] }
fn d_im_merge() -> u64 { 10 }
fn default_work_directions() -> Vec<String> {
    vec![
        "团队技术赋能与工具提效（工具/配置上线、需求提交与排期跟进、上线验收、答疑支持、培训）".into(),
        "首联五轮沟通与质量监测（字段口径、用户分层、评分、看板）".into(),
        "销冠智能体与用户画像（实时指导、组织架构、业务上线）".into(),
        "growAI与21天回捞（往期托管、标签分层、自动追单）".into(),
        "群转机器人与话术库（场景策略、SOP、预约转化）".into(),
        "智能问答策略（知识库、问答对、重放验证、NLG）".into(),
        "私域与低价课转化（AI介入、回复率、提课转化）".into(),
        "学情采集与标签（薄弱学科、对话采集、家长画像）".into(),
        "数据与系统工具（脚本、看板、部署、账号与链路）".into(),
        "业务复盘与团队运营（批次数据、承接动作、培训帮带）".into(),
        "会议与需求协同（产研对齐、需求文档、排期确认）".into(),
        "WorkLog日报周报（模板、知识沉淀、报告优化）".into(),
    ]
}
fn d_report_template() -> String { DEFAULT_REPORT_TEMPLATE.to_string() }
fn d_weekly_template() -> String { DEFAULT_WEEKLY_TEMPLATE.to_string() }

pub const DEFAULT_REPORT_TEMPLATE: &str = r#"📋 日报（日期）

今日主线：一句话说明今天主要在推进什么（没有明确主线时删除本行）。

今日核心成果
1. 主题：今天这件事推进到的最终结果，写具体名称和数字。价值：给团队/业务带来的实际提升。
2. 主题：……

推进中的重点事项
- 事项：当前状态，卡点与下一步；等待谁时直接点名。

明日计划
1. 具体动作
2. 具体动作
3. 具体动作

需要协调
- 只写确实需要他人、数据、权限或排期配合的事项。

口述版（语音发群用）
今天主要做了几件事。第一……（用口语把今天的成果与推进连贯讲一遍，适合 40-60 秒读完，第一人称，不用序号不用加粗）

要求：全篇用普通文本书写，不使用任何 Markdown 加粗符号；成果只写「最终结果 + 价值」，不写过程、不写“做了什么”；【篇幅硬约束：成果最多 3 条，只保留今天最值得让老板看的事；每条成果「结果」不超过 2 句、「价值」只写 1 句；推进中最多 3 条、每条一句话；需要协调最多 2 条；正文（不含口述版）总字数控制在 500 字以内，宁少勿多，次要事项直接删掉】；技术运营视角——优先写为团队/业务提效的动作（工具/配置上线、需求提交与排期跟进、推动开发进度、上线验收、上线后答疑与问题解决、业务协同）；每项成果必须出现至少一个具体名词（工具名/功能名/需求名/系统名/人名），事件统计数字只做汇总补充、绝不能替代具体内容——例如写“上线『群内点歌与报备插件』给团队用”，而不是“上线 2 个工具”；同一主题方向的多项改善合并成一条、用正常序号列出（如多项 AI 话术/策略调整合并为“智能问答话术与策略优化”一条），禁止把同一主题拆成多条；同一件事只写今天最终推进到的状态，不按时间罗列中间过程；涉及本人一律第一人称（我），绝不出现把本人姓名当第三方的表述；开发实现过程（环境调试、写脚本、终端操作、代码细节）一律不写，开发只在“交付了什么、给谁用”层面写一句；按项目合并重复记录，一件事只出现一次；严格区分已完成/进行中/待确认；没有内容的栏目直接删除；明日计划最多 3 条，只能来自记录中的待办或下一步；不写应用时长、空指标表、虚构数字、预计完成时间或额外总结。"#;

pub const DEFAULT_WEEKLY_TEMPLATE: &str = r#"📊 周报复盘（M月D日 - M月D日）

一、本周核心事件推进（只写技术侧，业务侧内容不写）
1. 事件名：本周推进到的结果（具体名称+数字）。价值：对业务/团队的实际提升。
2. 事件名：……

二、本周卡点
1. 什么事项被什么卡住，需要谁配合或需要什么资源。
2. ……

三、下周计划（重点解决本周卡点）
1. 对应卡点：下周的具体动作。
2. ……

四、本周感悟
- 围绕本周投入最多、提得最多的主线（如销冠看板、ABCD分层）写一段感悟：做得好的、要改进的、下阶段的启发；有周会复盘纪要时结合纪要一起写。

要求：以本周每日日报为基准聚合，只写技术侧内容（工具上线、需求推进、答疑支持、开发实现、会议中的技术议题），纯业务动作（业务补量方案、转化数据、外呼执行等）不写；全篇用普通文本书写，不使用任何 Markdown 加粗符号；核心事件最多 5 条，只保留本周最值得汇报的，每条写「最终结果 + 价值」，不写过程；卡点最多 3 条；下周计划最多 4 条，用正常序号，不用表格、不用 P0/P1 标记；每项必须出现具体名称（工具名/需求名/问题主题/人名），统计数字只做汇总补充、绝不能替代具体内容；涉及本人一律第一人称（我）；只写本周有实质变化/推进的事项，一周没新动作的直接删除，与上周相比必须能看出新增了什么；不编造数字、日期、负责人、风险或完成状态；不写应用时长、泛泛总结、空指标表和 AI 套话。"#;

impl Default for Settings {
    fn default() -> Self {
        Self {
            interval_minutes: 3,
            recording_enabled: true,
            model_base_url: "https://api.deepseek.com".into(),
            model_name: "deepseek-v4-flash-vision-exp".into(),
            model_api_key: String::new(),
            report_template: DEFAULT_REPORT_TEMPLATE.into(),
            weekly_template: DEFAULT_WEEKLY_TEMPLATE.into(),
            weekly_review_notes: String::new(),
            weekly_review_link: String::new(),
            reference_samples: String::new(),
            work_directions: default_work_directions(),
            feishu_enabled: true,
            feishu_base_token: "OIYSbZpouay8umsfte9c7KyBnye".into(),
            feishu_table_id: "tbl0i1AAknL19gT8".into(),
            feishu_dept: "转化".into(),
            feishu_user_name: String::new(),
            feishu_user_open_id: String::new(),
            feishu_auto_push_enabled: true,
            feishu_push_hour: 18,
            feishu_push_minute: 10,
            daily_push_weekdays: vec![3, 4, 5, 6, 7],
            im_listener_enabled: true,
            im_merge_minutes: 10,
            im_chat_filter: String::new(),
            local_report_enabled: true,
            knowledge_doc_token: String::new(),
            knowledge_archive_enabled: true,
            meeting_links: String::new(),
            meeting_notes: String::new(),
            meeting_auto_fetch: true,
            meeting_auto_vc: true,
            exclude_keywords: String::new(),
        }
    }
}

pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// 数据目录固定在用户目录（%APPDATA%\WorkLog\data），与 exe 所在位置无关：
/// 无论从哪一份 worklog.exe 启动（便携版、构建目录、快捷方式），
/// 看到的都是同一份记录，避免“换了个 exe 记录就没了”。
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(exe_dir);
    let d = base.join("WorkLog").join("data");
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn records_raw_dir() -> PathBuf {
    let d = data_dir().join("records").join("raw");
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

/// 自然日窗口：[(date) 00:00:00, (date+1) 00:00:00)。
/// 按自然日记录：过 0 点就算下一天，不跨天、不并入前一日。
pub fn natural_day_window(date: &str) -> (String, String) {
    let Ok(d) = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d") else {
        return (String::new(), String::new());
    };
    let next = (d + chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
    (format!("{date}T00:00:00"), format!("{next}T00:00:00"))
}

/// 工作周锚点：所属周期的周三（工作周期 = 周三 ~ 周日，周一周二休息）
pub fn week_start_wednesday(anchor: chrono::NaiveDate) -> chrono::NaiveDate {
    let wd = anchor.weekday().number_from_monday(); // 1=周一 … 7=周日
    let back = if wd >= 3 { wd - 3 } else { wd + 4 };
    anchor - chrono::Duration::days(back as i64)
}

/// 记录上次成功推送时刻（供概览“已推送”状态与同日去重）
pub fn mark_pushed(ts: &str) {
    let _ = std::fs::write(
        data_dir().join("last_push.json"),
        serde_json::json!({ "ts": ts }).to_string(),
    );
}

/// 当日「勾选进日报」的事件 key 列表（人工精选；无文件 = 全部事件）
pub fn selection_path(date: &str) -> PathBuf {
    let d = data_dir().join("selection");
    let _ = std::fs::create_dir_all(&d);
    d.join(format!("{date}.json"))
}

pub fn load_selection(date: &str) -> Option<Vec<String>> {
    std::fs::read_to_string(selection_path(date))
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<String>>(&t).ok())
}

pub fn save_selection(date: &str, keys: &[String]) {
    if let Ok(data) = serde_json::to_string(keys) {
        let _ = std::fs::write(selection_path(date), data);
    }
}

pub fn reports_dir() -> PathBuf {
    let d = data_dir().join("reports");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// 本地缓存日报（生成后落盘，回溯秒开）
pub fn save_report(date: &str, text: &str) {
    let _ = std::fs::write(reports_dir().join(format!("{date}.md")), text);
}

pub fn load_report(date: &str) -> Option<String> {
    std::fs::read_to_string(reports_dir().join(format!("{date}.md"))).ok()
}

/// 运行日志（追加写）：采集/生成/推送的关键事件与错误，便于排查
pub fn log_line(msg: &str) {
    use std::io::Write;
    let path = data_dir().join("worklog.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{} {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), msg);
    }
}

pub fn load_settings() -> Settings {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(s: &Settings) -> std::io::Result<()> {
    let data = serde_json::to_string_pretty(s).unwrap();
    std::fs::write(settings_path(), data)
}
