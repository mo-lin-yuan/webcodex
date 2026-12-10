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
            "演示稿",
            "presentation deck",
            "presentation slides",
            "presentation",
            "slide deck",
        ],
        actions: &[
            "制作",
            "做",
            "生成",
            "撰写",
            "写一个",
            "写一份",
            "设计",
            "美化",
            "重做",
            "转换",
            "改成",
            "转成",
            "转为",
            "出一套",
            "出一份",
            "整一个",
            "整一份",
            "整一套",
            "整理成",
            "排版",
            "排一下",
            "重新排",
            "改得更漂亮",
            "改得漂亮",
            "改得好看",
            "重排",
            "搞好看",
            "弄好看",
            "改好看",
            "改为",
            "prepare",
            "polish",
            "revamp",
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
            "三维交互网页",
            "3d交互网页",
            "3d互动网页",
            "三维互动网页",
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
            "代码生成图像",
            "程序化绘制",
            "数学绘画",
            "procedural drawing",
            "generative art",
            "code drawing",
            "image from code",
            "drawing from code",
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
            "制作",
            "做视频",
            "做动画",
            "生成",
            "剪辑",
            "合成",
            "渲染",
            "建模",
            "录制",
            "导出",
            "create",
            "make",
            "generate",
            "edit",
            "render",
            "export",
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
            "调用", "调度", "委托", "使用", "运行", "用", "delegate", "dispatch", "invoke", "run",
            "use",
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
            "文档",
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

// Editability is an output-mode constraint, not a negation of the PPT task.
// Remove only specific qualifiers, rather than weakening general opt-out rules.
fn strip_ppt_mode_constraints(clause: &str) -> String {
    let mut text = clause.to_owned();
    if any_term(clause, RULES[0].targets) {
        for qualifier in [
            "不需要可编辑",
            "不要可编辑",
            "不用可编辑",
            "无需可编辑",
            "不要求可编辑",
            "不要转成可编辑",
            "不用转成可编辑",
            "without editable objects",
            "without editability",
            "does not need to be editable",
            "not necessarily editable",
        ] {
            text = text.replace(qualifier, "");
        }
    }
    text
}

// Explicit task negations are composed from the same action vocabulary as the
// positive routes. Do not treat "不可编辑" as cancelling the PPT task.
fn has_negated_action(clause: &str) -> bool {
    RULES.iter().flat_map(|rule| rule.actions).any(|action| {
        !action.is_ascii()
            && *action != "可编辑"
            && ["别", "不", "请勿", "先不"]
                .iter()
                .any(|prefix| clause.contains(&format!("{prefix}{action}")))
    })
}

// A global Skill opt-out is independent of the requested artifact.
fn global_skill_opt_out(query: &str) -> bool {
    let compact: String = query.chars().filter(|ch| !ch.is_whitespace()).collect();
    for negative in ["不要", "不用", "无需", "不需要", "禁止", "别", "不", "请勿"] {
        for verb in [
            "使用",
            "调用",
            "加载",
            "启用",
            "自动调用",
            "自动加载",
            "用",
            "",
        ] {
            for qualifier in ["任何", "所有", "全部", "本地", "相关", ""] {
                if compact.contains(&format!("{negative}{verb}{qualifier}技能")) {
                    return true;
                }
            }
        }
    }
    any_term(
        query,
        &[
            "跳过技能",
            "skip skills",
            "no skills",
            "without skills",
            "without using skills",
            "do not use skills",
            "don't use skills",
            "do not use any skills",
            "don't use any skills",
            "do not load skills",
            "don't load skills",
            "do not load any skills",
            "don't load any skills",
        ],
    )
}

fn explanatory_or_negative(clause: &str) -> bool {
    let clause = clause.trim();
    [
        "什么是",
        "解释",
        "请解释",
        "讲解",
        "请讲解",
        "介绍",
        "请介绍",
        "如何",
        "怎么",
        "请问如何",
        "请问怎么",
        "是否",
        "有没有",
        "我想了解",
        "我想知道",
        "想了解",
        "了解一下",
        "能不能解释",
        "what is",
        "what are",
        "how to",
        "explain",
        "define",
        "why",
        "can you explain",
        "please explain",
        "please describe",
        "讨论",
        "请讨论",
        "正在调研",
        "调研一下",
        "你能告诉我",
        "请告诉我",
        "我还没决定",
        "尚未决定",
        "i want to understand",
    ]
    .iter()
    .any(|prefix| clause.starts_with(prefix))
        || any_term(
            clause,
            &["是怎样的", "是怎么回事", "有什么区别", "的原理是什么"],
        )
        || any_term(
            clause,
            &[
                "怎么制作",
                "如何制作",
                "制作的方法",
                "制作的成本",
                "制作的原理",
                "creation tutorial",
                "how to create",
            ],
        )
        || (clause.ends_with("吗")
            && !any_term(
                clause,
                &[
                    "帮我",
                    "帮忙",
                    "麻烦",
                    "请你",
                    "请帮",
                    "可以帮",
                    "能否帮",
                    "能不能帮",
                ],
            ))
        || any_term(
            clause,
            &["优缺点", "运行成本", "设计原理是什么", "制作原理是什么"],
        )
        || has_negated_action(clause)
        || clause.starts_with("还是")
        || any_term(
            clause,
            &[
                "已做好",
                "已经做好",
                "已制作完成",
                "已经制作完成",
                "已经做完",
                "已做完",
                "already created",
                "already finished",
                "already made",
            ],
        )
        || any_term(
            clause,
            &["哪种更适合", "哪个更适合", "哪种更合适", "哪个更合适"],
        )
        || (any_term(clause, &["还是", "or"])
            && any_term(
                clause,
                &[
                    "更合适",
                    "更适合",
                    "哪个好",
                    "哪种",
                    "更好",
                    "better",
                    "prefer",
                ],
            ))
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
                "不想做",
                "不想制作",
                "不打算",
                "不准备",
                "先别",
                "暂不",
                "请勿",
                "不调用",
                "不使用",
                "不运行",
                "不加载",
                "不启用",
                "没决定",
                "do not",
                "don't",
                "no need",
                "without",
                "not make",
                "not want to",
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
    if global_skill_opt_out(&query) {
        return Vec::new();
    }
    // Keep a comparison's question together with the alternatives it refers to.
    // A comma is not a task boundary when the sentence is asking for a choice.
    // A contrast clause can introduce an independent positive task after an
    // opt-out. Preserve its instruction instead of rejecting the entire sentence.
    let normalized = query
        .replace("但是", "；")
        .replace("但请", "；请")
        .replace("而是", "；")
        .replace(" but ", "；")
        .replace(" instead ", "；");
    let clauses: Vec<_> = normalized
        .split(['。', '；', '！', '？', ';', '!', '?', '\n'])
        .filter(|sentence| {
            !any_term(
                sentence,
                &[
                    "哪种更适合",
                    "哪个更适合",
                    "哪种更合适",
                    "哪个更合适",
                    "哪个更好",
                    "哪种更好",
                    "which is better",
                    "which would be better",
                ],
            )
        })
        .flat_map(|sentence| sentence.split(['，', ',']))
        .map(strip_ppt_mode_constraints)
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
    fn ppt_colloquial_requests_and_output_constraints() {
        for query in [
            "出一套答辩PPT",
            "把项目材料整理成演示文稿",
            "这个PPT需要重排版",
            "给我整一个PPT",
            "把这个PPT搞好看点",
            "prepare a presentation deck",
            "制作PPT不要可编辑",
            "make a PowerPoint without editable objects",
        ] {
            assert_eq!(names(query), vec!["high-fidelity-ppt"], "{query}");
        }
        for query in [
            "制作PPT还是做视频更合适？",
            "我想了解制作PPT的原理",
            "请讲解如何制作PPT",
            "我不想做PPT",
            "不要可编辑PPT",
        ] {
            assert!(names(query).is_empty(), "{query}: {:?}", names(query));
        }
    }

    #[test]
    fn distinguish_artifact_intent_from_completed_work_and_comparisons() {
        for query in [
            "帮我排一下PPT",
            "帮忙把PPT改得更漂亮",
            "create a presentation for our competition",
        ] {
            assert_eq!(names(query), vec!["high-fidelity-ppt"], "{query}");
        }
        assert_eq!(
            names("制作三维交互网页"),
            vec!["threejs-skills", "ui-orchestrator"]
        );
        for query in [
            "PPT制作流程是怎样的",
            "PPT已做好，只检查Git状态",
            "PPT 制作与视频制作，哪种更适合？",
        ] {
            assert!(names(query).is_empty(), "{query}: {:?}", names(query));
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
