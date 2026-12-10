//! Conservative, local operator policy for the installed Skill set.
//! Keep aliases separate from canonical discovery and authorization. This
//! selects candidates, never runs scripts or grants permissions.
const MAX_ROUTES: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RouteMatch {
    pub(super) name: &'static str,
    pub(super) match_kind: &'static str,
}

struct Rule {
    name: &'static str,
    targets: &'static [&'static str],
    actions: &'static [&'static str],
}

// Domain-specific routes precede the general engineering/control routes.
// Chinese phrases and English word boundaries are intentional: a mere
// artifact mention, e.g. "PPT 是什么", must not activate a Skill.
const RULES: &[Rule] = &[
    Rule {
        name: "high-fidelity-ppt",
        targets: &[
            "ppt",
            "pptx",
            "powerpoint",
            "slide",
            "slides",
            "幻灯片",
            "演示文稿",
            "答辩演示稿",
        ],
        actions: &[
            "制作",
            "做",
            "生成",
            "设计",
            "美化",
            "重做",
            "转换",
            "改成",
            "转成",
            "可编辑",
            "create",
            "make",
            "generate",
            "design",
            "build",
            "convert",
            "edit",
            "redesign",
        ],
    },
    Rule {
        name: "game-reinforcement-learning-webcodex",
        targets: &[
            "强化学习",
            "游戏ai",
            "game ai",
            "reinforcement learning",
            "ppo",
            "dqn",
            "heroesbench",
            "heroesrl",
        ],
        actions: &[
            "训练",
            "评测",
            "实验",
            "科研",
            "开发",
            "继续",
            "研究",
            "推进",
            "train",
            "evaluate",
            "implement",
            "benchmark",
            "research",
            "continue",
        ],
    },
    Rule {
        name: "academic-paper-webcodex",
        targets: &[
            "科研",
            "论文",
            "学术",
            "文献综述",
            "research paper",
            "manuscript",
            "literature review",
            "scientific experiment",
            "research",
        ],
        actions: &[
            "写", "撰写", "推进", "继续", "设计", "审稿", "调研", "实验", "修订", "write", "draft",
            "review", "revise", "design", "continue", "conduct", "prepare",
        ],
    },
    Rule {
        name: "prompt-engineering-webcodex",
        targets: &["提示词", "prompt", "prompts", "system prompt"],
        actions: &[
            "写", "编写", "优化", "设计", "改", "评估", "draft", "write", "improve", "design",
            "evaluate", "revise",
        ],
    },
    Rule {
        name: "img2threejs",
        targets: &["三维", "3d", "机器人模型", "three.js", "threejs"],
        actions: &[
            "根据图片",
            "根据这张图",
            "根据参考图",
            "参考图",
            "参考图片",
            "图片转",
            "图像转",
            "from an image",
            "from this image",
            "reference image",
            "image to",
            "image-to-3d",
        ],
    },
    Rule {
        name: "threejs-skills",
        targets: &[
            "three.js",
            "threejs",
            "三维网页",
            "3d网页",
            "三维展示",
            "3d viewer",
            "webgl",
            "3d web",
        ],
        actions: &[
            "开发",
            "设计",
            "制作",
            "构建",
            "实现",
            "交互",
            "建模",
            "build",
            "develop",
            "create",
            "design",
            "implement",
        ],
    },
    Rule {
        name: "procedural-drawing-webcodex",
        targets: &[
            "程序化绘图",
            "代码绘图",
            "代码画图",
            "代码绘画",
            "数学绘画",
            "procedural drawing",
            "generative art",
            "code drawing",
            "像素级比较",
            "图像拟合",
            "图像重建",
            "海报重绘",
        ],
        actions: &[
            "用",
            "做",
            "生成",
            "绘制",
            "复现",
            "拟合",
            "比较",
            "create",
            "draw",
            "generate",
            "compare",
            "reconstruct",
            "render",
        ],
    },
    Rule {
        name: "creative-software-automation",
        targets: &[
            "视频",
            "剪映",
            "blender",
            "unity",
            "photoshop",
            "illustrator",
            "配音",
            "动画",
            "ffmpeg",
            "video",
            "narration",
            "voiceover",
        ],
        actions: &[
            "制作", "生成", "剪辑", "合成", "渲染", "建模", "录制", "导出", "create", "make",
            "generate", "edit", "render", "export",
        ],
    },
    Rule {
        name: "ui-orchestrator",
        targets: &[
            "ui",
            "前端",
            "网页",
            "界面",
            "控制台",
            "dashboard",
            "frontend",
            "web page",
            "website",
        ],
        actions: &[
            "开发",
            "设计",
            "美化",
            "优化",
            "做",
            "制作",
            "改",
            "build",
            "design",
            "improve",
            "redesign",
            "implement",
        ],
    },
    Rule {
        name: "local-ai-cli-control",
        targets: &["codex", "qoder", "antigravity", "ai cli", "acp"],
        actions: &[
            "调用", "调度", "委托", "使用", "运行", "delegate", "dispatch", "invoke", "run", "use",
        ],
    },
    Rule {
        name: "dev-expert",
        targets: &[
            "代码",
            "程序",
            "软件",
            "api",
            "bug",
            "code",
            "software",
            "application",
            "backend",
        ],
        actions: &[
            "开发",
            "修复",
            "重构",
            "实现",
            "调试",
            "测试",
            "fix",
            "implement",
            "refactor",
            "debug",
            "develop",
            "test",
            "build",
        ],
    },
    Rule {
        name: "webcodex-fast-control",
        targets: &[
            "本地电脑",
            "电脑",
            "windows",
            "文件",
            "目录",
            "浏览器",
            "桌面",
            "browser",
            "local files",
            "desktop",
        ],
        actions: &[
            "操作",
            "整理",
            "批量",
            "移动",
            "查看",
            "打开",
            "自动化",
            "控制",
            "导入",
            "检查",
            "清理",
            "organize",
            "automate",
            "control",
            "open",
            "move",
            "inspect",
            "rename",
        ],
    },
];

fn term(text: &str, needle: &str) -> bool {
    if !needle.is_ascii() {
        return text.contains(needle);
    }
    let word = |ch: char| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-';
    text.match_indices(needle).any(|(start, value)| {
        !text[..start].chars().next_back().is_some_and(word)
            && !text[start + value.len()..].chars().next().is_some_and(word)
    })
}

fn any_term(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| term(text, needle))
}

fn explanatory_or_negative(clause: &str) -> bool {
    let clause = clause.trim();
    [
        "什么是",
        "解释",
        "请解释",
        "讲解",
        "介绍",
        "请介绍",
        "如何",
        "怎么",
        "是否",
        "有没有",
        "what is",
        "what are",
        "how to",
        "explain",
        "define",
        "why",
    ]
    .iter()
    .any(|prefix| clause.starts_with(prefix))
        || any_term(
            clause,
            &[
                "不要",
                "不用",
                "无需",
                "禁止",
                "不需要",
                "不制作",
                "不做",
                "do not",
                "don't",
                "no need",
                "without",
            ],
        )
}

pub(super) fn select_routes(instruction: &str) -> Vec<RouteMatch> {
    // The work_on_project contract already caps instructions at 4000 chars.
    let query = instruction
        .chars()
        .take(4000)
        .collect::<String>()
        .to_lowercase();
    if any_term(
        &query,
        &[
            "不要用技能",
            "不要使用技能",
            "不用技能",
            "不使用技能",
            "不要调用技能",
            "不加载技能",
            "不要加载技能",
            "without skills",
            "do not use skills",
            "don't use skills",
            "do not load skills",
            "don't load skills",
        ],
    ) {
        return Vec::new();
    }
    let clauses: Vec<_> = query
        .split(['，', '。', '；', '！', '？', ',', ';', '!', '?', '\n'])
        .filter(|clause| !explanatory_or_negative(clause))
        .collect();
    let mut matches = Vec::new();
    // Explicit named selection wins, but only known local names are eligible
    // for auto-loading. Canonical discovery still proves actual membership.
    for rule in RULES {
        let mention = format!("@{}", rule.name);
        if clauses.iter().any(|clause| term(clause, &mention)) {
            matches.push(RouteMatch {
                name: rule.name,
                match_kind: "explicit_name",
            });
        }
    }
    // A request ABOUT the Skill system must not be confused with a request
    // to perform the example tasks embedded in that request.
    let routing_discussion = any_term(
        &query,
        &[
            "技能路由",
            "skill routing",
            "skill router",
            "skill 路由",
            "路由机制",
            "路由测试",
        ],
    );
    if !routing_discussion {
        for rule in RULES {
            if matches.iter().any(|item| item.name == rule.name) {
                continue;
            }
            if clauses
                .iter()
                .any(|clause| any_term(clause, rule.targets) && any_term(clause, rule.actions))
            {
                matches.push(RouteMatch {
                    name: rule.name,
                    match_kind: "task_alias",
                });
            }
        }
    }
    matches.truncate(MAX_ROUTES);
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(query: &str) -> Vec<&'static str> {
        select_routes(query)
            .into_iter()
            .map(|route| route.name)
            .collect()
    }

    #[test]
    fn routes_all_twelve_installed_skill_domains() {
        for (query, expected) in [
            ("帮我制作蓝桥杯答辩PPT", "high-fidelity-ppt"),
            ("Create a PowerPoint deck", "high-fidelity-ppt"),
            ("把这个PPT转成可编辑的", "high-fidelity-ppt"),
            ("继续强化学习训练", "game-reinforcement-learning-webcodex"),
            ("撰写学术论文", "academic-paper-webcodex"),
            ("优化长期执行提示词", "prompt-engineering-webcodex"),
            ("根据这张图制作机器人三维模型", "img2threejs"),
            ("开发 Three.js 三维展示网页", "threejs-skills"),
            ("用代码画图", "procedural-drawing-webcodex"),
            ("制作比赛演示视频", "creative-software-automation"),
            ("美化这个前端界面", "ui-orchestrator"),
            ("调用 Qoder 修复独立任务", "local-ai-cli-control"),
            ("修复代码中的 bug", "dev-expert"),
            ("整理 Windows 本地文件", "webcodex-fast-control"),
        ] {
            assert_eq!(names(query).first().copied(), Some(expected), "{query}");
        }
    }

    #[test]
    fn explicit_multiskill_and_negation_are_bounded() {
        assert_eq!(
            names("继续强化学习科研"),
            vec![
                "game-reinforcement-learning-webcodex",
                "academic-paper-webcodex"
            ]
        );
        assert_eq!(names("制作答辩PPT，不要可编辑"), vec!["high-fidelity-ppt"]);
        assert_eq!(
            names("@dev-expert 修复代码；制作PPT"),
            vec!["dev-expert", "high-fidelity-ppt"]
        );
        assert_eq!(
            select_routes("@high-fidelity-ppt")[0].match_kind,
            "explicit_name"
        );
        for query in [
            "PPT是什么",
            "什么是PPT",
            "请解释如何制作PPT",
            "不要制作PPT",
            "制作PPT，不要使用技能",
            "What is a PowerPoint slide",
            "How to create a PPT",
            "开发 Skill Router，测试制作PPT",
            "讨论二叉树",
            "pptxfile",
            "@high-fidelity-ppt-other",
        ] {
            assert!(names(query).is_empty(), "{query}: {:?}", names(query));
        }
        assert_eq!(names("制作PPT；生成视频；修复代码").len(), MAX_ROUTES);
    }
}
