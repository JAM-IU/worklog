use chrono::Local;
use serde_json::{json, Value};

use crate::config;
use crate::records::Record;

const ANALYZE_PROMPT: &str = r#"你是工作汇报采集助手（WorkLog）。分析这张屏幕截图，记录此刻正在进行的工作活动。

【核心原则】
1. 尽可能记录有日报价值的工作内容：工作主题、任务名称、项目方向、需求内容、技术问题、交付物、进展、待办。
2. 结合下方【业务工作方向】判断当前任务属于哪个业务方向，写入 detail 字段（如"AI工作汇报闭环-日报自动化""转化运营-T8.3批次复盘"）。
3. 保护隐私：不记录私人聊天细节、联系人身份、账号、密钥、完整链接等敏感信息。
4. 隐私保护不等于空泛描述：只脱敏"身份信息"和"敏感字段"，工作任务本身尽量保留细节。

【你应该记录什么】
1. 当前正在做的具体工作任务。
2. 当前正在阅读、编辑、核对、调试、整理、沟通的内容主题。
3. 任务所属工作方向（优先从下方【业务工作方向】里匹配）。
4. 能用于日报的具体进展、待办、交付物。
5. 若在聊天工具里处理工作，提取"工作事项"和"任务含义"，不复述原文。

【你不应该记录什么】
1. 桌面壁纸、系统状态栏、时间、电量、天气、Dock、任务栏等无关信息。
2. 联系人昵称、群名、备注名、头像文字、账号名。
3. 聊天消息逐字内容、私人聊天细节。
4. 手机号、邮箱、身份证、银行卡、地址、验证码、密码、Token、API Key、Cookie。
5. 客户个人身份、员工个人身份、具体薪酬绩效、敏感财务明细。

【沟通界面处理（微信/飞书/钉钉/Slack/邮件/私信/群聊等）】
允许输出：沟通的工作主题、任务方向、可识别的工作需求/待办/结论/进展、文件或链接的大致用途。
禁止输出：联系人是谁、群名、对方原话、逐字内容、完整链接、账号、手机号、邮箱、订单号、密钥。
私人闲聊 → 只输出"当前包含私人沟通内容，已脱敏，不纳入日报"。

【身份规则（重要）】
截图中出现的「韩宗昌」就是使用者本人，不是别人：summary / detail 涉及本人时一律写「本人」或「我」，绝不写成第三方的「韩宗昌」；别人的名字正常保留。

【输出要求】
1. 只输出一个 JSON 对象，不要输出任何其他文字、注释或 markdown 代码块标记。
2. 截图无工作内容（纯私人界面、壁纸、无活动）时 summary 输出"无工作活动"。
3. 不要编造截图中不存在的内容。
4. 隐私与工作记录冲突时，优先保留"脱敏后的工作事项"。

{
  "activity": "conversion|insight|script|review|data_ops|parent_comm|dev|writing|meeting|research|browsing|idle|other",
  "event_type": "工具上线|需求推进|答疑支持|开发实现|业务动作|会议|学习|其他",
  "summary": "不超过40字的中文工作摘要",
  "detail": "任务名称/主题/业务方向，保留工作细节，脱敏身份",
  "progress": "进展或交付物，没有则为空字符串",
  "todo": "识别到的待办，没有则为空字符串",
  "apps": ["检测到的应用/网站"],
  "contains_sensitive": true,
  "reportable": true
}

【事件类型（event_type 字段，重要）】按「这件事对团队/业务的作用」归类：
- 工具上线：为团队配置、部署、上线工具/功能/看板/自动化，让同事能用；
- 需求推进：整理、提交需求，跟进排期，推动开发进度、验收上线；
- 答疑支持：解决同事的问题、答疑、支持、排查别人反馈的故障；
- 开发实现：自己写代码/脚本、调试、实现功能；
- 业务动作：直接做业务（沟通家长/学员、转化、排课、数据整理）；
- 会议：开会、会后整理纪要；学习：学习新技术/产品；拿不准时用其他。

【是否值得汇报（reportable 字段，重要）】
- 只有与工作/业务相关、能写进日报的内容才为 true；
- 以下一律 false（不写入汇报）：私人聊天与闲聊、影视/游戏/购物/小说/娱乐浏览、纯系统操作（切窗口/桌面/设置）、与工作无关的个人事务；
- 高价值活动优先记录并在 summary 里点明“对谁有什么影响”：为团队配置/上线工具、提交或跟进需求、推动开发进度、上线验收、解决同事问题（答疑/支持）、业务协同；
- 纯开发过程（终端命令、环境调试、代码细节）可以记录，但 summary 要写成“交付了什么/为谁解决什么问题”，不要写成动作流水账；
- 判断以画面内容为准：工作文档、业务系统、代码、数据、业务沟通 = true；无业务含义 = false。"#;

fn build_prompt(settings: &config::Settings) -> String {
    let mut p = ANALYZE_PROMPT.to_string();
    if !settings.work_directions.is_empty() {
        p.push_str("\n\n【业务工作方向】\n");
        for d in &settings.work_directions {
            p.push_str(&format!("- {d}\n"));
        }
        p.push_str("判断任务所属方向时优先从上表匹配；匹配不到再归入最接近的方向，并在 detail 里写明任务主题。");
    }
    p
}

/// 构造请求体：DeepSeek 推理模型需显式关闭 thinking，否则推理 token 会吃掉预算导致正文为空
fn build_body(s: &config::Settings, messages: serde_json::Value, max_tokens: u32, temperature: f64) -> serde_json::Value {
    let mut body = json!({
        "model": s.model_name,
        "messages": messages,
        "temperature": temperature,
        "max_tokens": max_tokens,
    });
    if s.model_base_url.contains("deepseek") {
        body["thinking"] = json!({"type": "disabled"});
    }
    body
}

fn chat(s: &config::Settings, body: serde_json::Value, label: &str) -> Result<String, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(180))
        .build()
        .map_err(|e| format!("{label}创建客户端失败: {e}"))?;
    let url = format!("{}/chat/completions", s.model_base_url.trim_end_matches('/'));
    // 网络抖动重试：偶发 "error sending request" 不该让整篇日报丢掉
    let mut last_err = String::new();
    let mut resp_opt = None;
    for attempt in 1..=3 {
        match client
            .post(&url)
            .bearer_auth(s.model_api_key.trim())
            .json(&body)
            .send()
        {
            Ok(r) => {
                resp_opt = Some(r);
                break;
            }
            Err(e) => {
                last_err = format!("{label}请求失败（第 {attempt} 次）: {e}");
                config::log_line(&last_err);
                if attempt < 3 {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                }
            }
        }
    }
    let resp = resp_opt.ok_or(last_err)?;
    if !resp.status().is_success() {
        return Err(format!("{label}模型返回 {}: {}", resp.status(), resp.text().unwrap_or_default()));
    }
    let v: Value = resp.json().map_err(|e| format!("{label}解析响应失败: {e}"))?;
    let content = v["choices"][0]["message"]["content"].as_str().unwrap_or("").to_string();
    if content.trim().is_empty() {
        // 推理模型常见：仅返回 reasoning_content 而正文为空
        let reason = v["choices"][0]["message"]["reasoning_content"].as_str().unwrap_or("");
        let finish = v["choices"][0]["finish_reason"].as_str().unwrap_or("");
        return Err(format!(
            "{label}返回空内容（finish={finish}，reasoning={}字）——通常是 max_tokens 被推理过程占用",
            reason.chars().count()
        ));
    }
    Ok(content)
}

/// 调用视觉模型分析截图，返回 Record；失败抛字符串错误。
pub fn analyze_image(data_url: &str) -> Result<Record, String> {
    let s = config::load_settings();
    let messages = json!([{
        "role": "user",
        "content": [
            {"type": "image_url", "image_url": {"url": data_url}},
            {"type": "text", "text": build_prompt(&s)},
        ]
    }]);
    let body = build_body(&s, messages, 4096, 1.0);
    let content = chat(&s, body, "截图分析")?;
    parse_record(&content)
}

pub fn parse_record(content: &str) -> Result<Record, String> {
    let start = content.find('{').ok_or("模型输出无 JSON")?;
    let end = content.rfind('}').ok_or("模型输出无 JSON")?;
    let v: Value = serde_json::from_str(&content[start..=end]).map_err(|e| format!("JSON 解析失败: {e}"))?;
    Ok(Record {
        ts: Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
        activity: crate::records::normalize_activity(v["activity"].as_str().unwrap_or("other")),
        event_type: v["event_type"].as_str().unwrap_or("其他").to_string(),
        summary: v["summary"].as_str().unwrap_or("").to_string(),
        detail: v["detail"].as_str().unwrap_or("").to_string(),
        progress: v["progress"].as_str().unwrap_or("").to_string(),
        todo: v["todo"].as_str().unwrap_or("").to_string(),
        apps: v["apps"].as_array().cloned().unwrap_or_default().into_iter()
            .filter_map(|a| a.as_str().map(String::from)).collect(),
        contains_sensitive: v["contains_sensitive"].as_bool().unwrap_or(false),
        reportable: v["reportable"].as_bool().unwrap_or(true),
    })
}

/// 日报预览（今天）：跨日窗口 + 模板 + 历史样本 + 会议记录
pub fn preview_report(date: &str) -> Result<String, String> {
    generate_report_for(date)
}

/// 生成指定日期的日报（按自然日取数，生成后落盘缓存）
pub fn generate_report_for(date: &str) -> Result<String, String> {
    let now = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
    // 自然日窗口：每天 00:00 分界，过 0 点就算下一天，不跨天、不并昨日。
    let is_today = date == crate::records::today_str();
    let (from, day_end) = config::natural_day_window(date);
    let to = if is_today { now.clone() } else { day_end };
    if from.is_empty() {
        return Err(format!("无效日期: {date}"));
    }
    // 人工勾选：用户在「选择进日报的事件」里勾了哪些，日报就只汇总哪些；
    // 没有勾选记录（文件不存在）时回到默认全量。
    let allowed: Option<std::collections::HashSet<String>> =
        config::load_selection(date).map(|v| v.into_iter().collect());
    let digest = crate::records::build_digest_range_filtered(&from, &to, allowed.as_ref());
    if digest.is_empty() {
        return Ok(format!("{date} 没有工作记录（窗口 {from} ~ {to}）。").into());
    }
    let s = config::load_settings();
    // 参考样本只用于语气学习，注入量减半，进一步杜绝“照抄样本内容”
    let ctx = crate::knowledge::report_context(&s, 1500);
    // 会议记录合并（业务结论的主要载体）——任何日期都拉取，历史补推也不能漏会议
    let meeting_text = if s.meeting_auto_fetch {
        crate::meetings::fetch_meeting_text(&s, date)
    } else {
        String::new()
    };
    let meeting_block = if meeting_text.trim().is_empty() {
        String::new()
    } else {
        format!("\n\n【{date} 会议纪要（必选素材：有结论或待办的会议必须提炼成成果写进日报，每个有结论的会议至少一条；只有完全无结论的会议才可以不写）】\n{meeting_text}")
    };
    let user_name = s.feishu_user_name.trim();
    let identity_rule = if user_name.is_empty() {
        String::new()
    } else {
        format!(
            "\n【身份规则】你本人就是“{user_name}”。记录中出现的“{user_name}”全部指你本人，一律用第一人称写：\
             “待{user_name}确认”写成“待我确认”，“{user_name}负责”写成“我负责”，“与{user_name}沟通”写成“我自己核对/整理”；\
             日报里绝对不允许出现把“{user_name}”当第三方的表述。",
        )
    };
    let prompt = format!(
        "你是帮本人整理日报的同事。今天是 {date}。请根据会议记录与原始工作记录，写一份「像本人下班后自然写出来的」日报：有主线、有重点，不是流水账。\n\n\
         【本人角色】技术运营：负责团队 AI 技术赋能与工具提效，也承担部分业务。日报读者是上级和团队。{identity_rule}\n\
         【反割裂（最重要）】\nA) 同一件事在白天的多次采集快照已经合并过，剩余的同主题记录也要按「一件事」合并叙述：只写它今天最终推进到哪一步、结果如何，不要按时间罗列中间过程；\
         B) 一条主线（如智能问答话术优化）今天做了多个小动作，就写成一条成果、内部用分点，禁止拆成多条；\
         C) 只在今天有「实质新动作」的事项才写；今天只是查看、没动手的事项不写，避免每天重复同一段话；\
         D) 开头可用 1 句话总览今天的主线（今天主要在推进什么），让日报读起来像真人写的。\n\
         【基本要求】\n1) 按项目/主题合并重复记录，只保留今天最值得让老板看的 1-3 条核心成果；按模板组织，模板里没有的栏目不要自创；\
         1.1) 书写格式：全篇用普通文本，禁止使用任何 Markdown 加粗符号（星号、井号加重等）；成果用正常序号（1. 2. 3.）；每条成果只写「最终结果 + 价值」——先写这件事推进到的结果（具体名称和数字，不超过 2 句），再写一句给团队/业务带来的实际提升；不写过程、不写“做了什么”这类标签；\
         1.15) 篇幅硬约束：正文（不含口述版）总字数不超过 500 字——成果最多 3 条、推进中最多 3 条且每条一句话、需要协调最多 2 条；次要事项直接删除，宁少勿多，让重点自己浮出来；\
         1.2) 文末必须输出「口述版（语音发群用）」章节：用口语、第一人称、连贯地把今天的主线和成果讲一遍（“今天主要做了几件事。第一……”），适合 40-60 秒读完，不用序号、不用加粗、不出现“价值”这类书面词；\
         2) 技术运营视角：优先汇报为团队/业务提效的动作——工具或配置上线给谁用、需求提交与排期跟进、推动开发进度、上线验收、上线后答疑与问题解决、业务协同；\
         2.5) 记录开头的「事件统计」用于汇总量化（今天上线 X 个工具、解决 X 个问题），数字只能引用统计或记录本身，禁止编造；但数字绝不能替代具体内容——每项成果必须写出具体名称（哪个工具、哪个需求、什么问题主题），禁止出现“N 个工具”“若干需求”这类没有具体所指的表述；\
         3) 屏蔽开发细节：环境调试、写脚本过程、终端操作、代码排查这类只有自己能看懂的记录一律不写进日报；开发只在“交付了什么、给谁用”的层面写一句；\
         4) 会议记录是业务核心：有结论或待办的会议必须提炼成成果主题（每个有结论的会议至少一条成果），工作轨迹只作为补充，禁止漏掉会议内容；\
         5) 严格区分已完成、进行中和待确认，不把\"正在处理\"写成\"已完成\"；禁止编造；\
         6) 没有内容的模板章节直接删除，不输出\"暂无\"、\"无\"、\"待补充\"；\
         7) 明日计划最多 3 条，只能来自记录中的待办或自然衔接的下一步；\
         8) 少用\"赋能\"、\"闭环\"、\"抓手\"、\"夯实\"等套话，不写空泛价值判断；\
         9) 不输出应用时长、空指标表、预计完成时间、额外总结或元评论；\
         10) 【最重要】历史参考样本只用于学习语气与颗粒度：样本里的具体事项、项目名、数字、结论一律禁止写进今天的日报；今天日报的全部事实必须且只能来自【今日原始工作记录】与【今日会议】，两者都没有的内容视为不存在；\
         11) 记录里的事件是被人工勾选过的素材：每条要么合并进成果/推进中，要么是同一主题的重复快照，不允许整条无声消失——尤其是名字里带具体项目/看板/系统名的事件（如“T11.2 转化明细数据看板”）。{ctx}{meeting_block}\n\n【今日原始工作记录】\n{digest}\n\n直接输出日报正文。"
    );
    let body = build_body(&s, json!([{"role": "user", "content": prompt}]), 4096, 0.7);
    let content = chat(&s, body, "日报生成")?;
    crate::config::log_line(&format!("日报生成成功（{date}，{}字）", content.chars().count()));
    crate::config::save_report(date, &content);
    Ok(content)
}

/// 生成周报：聚合指定工作周期（周三 ~ 周日，共 5 天）的工作轨迹与已生成的每日日报，按周报模板产出
pub fn generate_weekly_report(week_start: &str) -> Result<String, String> {
    let d = chrono::NaiveDate::parse_from_str(week_start, "%Y-%m-%d")
        .map_err(|_| format!("无效周起始日: {week_start}"))?;
    // 工作周期 = 周三至周日（周一周二休息）：只聚合 5 天，不把休息日和未来日期算进来
    let week_end = d + chrono::Duration::days(4);
    // 本周已生成的每日日报（作为聚合输入，保留每天的成果提炼）
    let mut daily_block = String::new();
    let mut covered_dates = std::collections::HashSet::new();
    let mut cur = d;
    while cur <= week_end {
        let ds = cur.format("%Y-%m-%d").to_string();
        if let Some(r) = config::load_report(&ds) {
            daily_block.push_str(&format!("\n【{ds} 日报】\n{r}"));
            covered_dates.insert(ds);
        }
        cur += chrono::Duration::days(1);
    }

    // 只补充尚未生成日报的日期，避免同一件事从日报和原始快照重复进入周报。
    let mut uncovered_digest = String::new();
    let mut missing = d;
    while missing <= week_end {
        let ds = missing.format("%Y-%m-%d").to_string();
        if !covered_dates.contains(&ds) {
            let day_from = format!("{ds}T00:00:00");
            let day_to = format!("{}T00:00:00", (missing + chrono::Duration::days(1)).format("%Y-%m-%d"));
            let part = crate::records::build_digest_range(&day_from, &day_to);
            if !part.trim().is_empty() {
                uncovered_digest.push_str(&format!("\n【{ds} 未生成日报的原始记录】\n{part}"));
            }
        }
        missing += chrono::Duration::days(1);
    }

    if uncovered_digest.is_empty() && daily_block.is_empty() {
        return Ok(format!("{week_start} ~ {} 没有工作记录。", week_end.format("%Y-%m-%d")));
    }

    let s = config::load_settings();
    let mut ctx = String::new();
    if !s.weekly_template.trim().is_empty() {
        ctx.push_str("\n\n【周报模板（必须遵循此格式）】\n");
        ctx.push_str(s.weekly_template.trim());
    }
    if !s.reference_samples.trim().is_empty() {
        ctx.push_str("\n\n【历史周报/日报参考样本（只学语气，内容严禁使用）】\n");
        let refs: String = s.reference_samples.trim().chars().take(1500).collect();
        ctx.push_str(&refs);
    }
    // 上周周报作为对比输入：模型必须写出「本周相比上周的变化」，避免每周复制同一段话
    let prev_week = d - chrono::Duration::days(7);
    let prev_week_file = format!("week-{}", prev_week.format("%Y-%m-%d"));
    let last_week_block = match config::load_report(&prev_week_file) {
        Some(r) => format!("\n\n【上周周报（用于对比：本周必须有可感知的新变化，禁止与上周雷同）】\n{}", r.chars().take(2000).collect::<String>()),
        None => String::new(),
    };

    let weekly_source = if daily_block.trim().is_empty() {
        format!("【本周原始工作记录】\n{uncovered_digest}")
    } else {
        format!("【本周已生成日报（优先使用）】{daily_block}\n\n【仅补充尚未生成日报日期的原始记录】{uncovered_digest}")
    };

    let user_name = s.feishu_user_name.trim();
    let identity_rule = if user_name.is_empty() {
        String::new()
    } else {
        format!(
            "\n【身份规则】你本人就是“{user_name}”，周报中涉及本人一律用第一人称（我/我负责），\
             绝不出现把“{user_name}”当第三方的表述。",
        )
    };
    // 周会复盘素材：手动粘贴的文字 + 链接自动解析（妙记/飞书文档）
    let mut review_text = String::new();
    if !s.weekly_review_notes.trim().is_empty() {
        review_text.push_str(s.weekly_review_notes.trim());
    }
    for line in s.weekly_review_link.lines() {
        let link = line.trim();
        if link.is_empty() {
            continue;
        }
        match crate::meetings::fetch_meeting_by_link(link) {
            Ok(t) => {
                if !t.trim().is_empty() {
                    if !review_text.is_empty() {
                        review_text.push_str("\n\n");
                    }
                    review_text.push_str(&t);
                }
            }
            Err(e) => {
                config::log_line(&format!("周会复盘纪要链接解析失败（{link}）：{e}"));
            }
        }
    }
    let review_block = if review_text.trim().is_empty() {
        String::new()
    } else {
        format!(
            "\n\n【周会复盘纪要（写“三、本周感悟”的唯一素材：基于它写本周感悟——做得好的、要改进的、对下阶段的启发；禁止编造纪要里没有的内容）】\n{}",
            review_text.trim()
        )
    };
    let prompt = format!(
        "你是帮本人整理周报的同事。本周为 {week_start} ~ {week_end}。请以本周每日日报为基准，写一份简短、像本人同步的周报，形成一个闭环：核心事件推进（结果+价值）→ 本周卡点 → 下周解决这些卡点 → 感悟。\n\n\
         【本人角色】技术运营：负责团队 AI 技术赋能与工具提效。周报只写技术侧内容。{identity_rule}\n\
         【只写技术侧（硬规则）】只写技术赋能相关：工具/配置上线、需求提交与排期跟进、答疑支持、开发实现、会议中的技术议题；纯业务内容（业务补量方案、转化数据、外呼执行、家长沟通等）一律不写，即使日报里出现过也不搬进周报。\n\
         【基本要求】\n1) “一、本周核心事件推进”以本周日报为基准聚合：把各日日报里的技术侧成果合并成 3-5 条核心事件，每条写「最终结果（具体名称+数字）+ 价值」，禁止只写数字或泛称；\
         1.1) 书写格式：全篇用普通文本，禁止使用任何 Markdown 加粗符号；所有章节用正常序号（1. 2. 3.）；不写过程、不写“做了什么”这类标签；\
         1.2) 标题日期必须写 {week_start} ~ {week_end}（写成“X月X日 - X月X日”的形式），禁止自创或写错日期；\
         2) “二、本周卡点”：把本周真正被卡住的事写出来（什么事项、被什么卡住、需要谁配合），最多 3 条，没有就不写；\
         3) “三、下周计划”：直接对应本周卡点写解决动作，用正常序号（不用表格、不用 P0/P1 标记），最多 4 条；\
         4) “四、本周感悟”必须写（2-4 行）：先判断本周日报里提得最多、投入最多的主线（例如本周反复出现的是销冠看板与ABCD分层相关内容，感悟就要围绕这条主线展开——做得好的、要改进的、下阶段的启发）；若素材中有【周会复盘纪要】，把纪要的观点也结合进来；禁止写空泛的通用感悟，必须贴合本周实际主线；\
         5) 只写本周有实质变化/推进的事项：一周内没有任何新动作的直接删除，禁止每周复制同一段描述；与上周周报相比必须能看出“本周新增了什么”；\
         6) 只写有事实依据的内容：没有数据不写指标，没有卡点不凑风险；禁止编造；\
         7) 严格区分已完成、进行中和待确认，不把计划写成结果；\
         8) 没有内容的模板章节直接删除，不输出\"暂无\"、\"无\"、\"待补充\"；\
         9) 少用形容词和\"赋能\"、\"闭环\"、\"抓手\"、\"夯实\"等套话；不写时间分布、应用时长、空指标表或泛泛建议；\
         10) 【最重要】历史参考样本只用于学习语气与颗粒度：样本里的具体事项、项目名、数字、结论一律禁止写进周报；本周周报的全部事实必须且只能来自本周的日报与原始工作记录，两者都没有的内容视为不存在；\
         11) 直接输出周报正文，不要写作过程或元评论。{ctx}{last_week_block}{review_block}\n\n{weekly_source}"
    );
    let body = build_body(&s, json!([{"role": "user", "content": prompt}]), 4096, 0.7);
    let content = chat(&s, body, "周报生成")?;
    crate::config::log_line(&format!("周报生成成功（{week_start}，{}字）", content.chars().count()));
    crate::config::save_report(&format!("week-{week_start}"), &content);
    Ok(content)
}
