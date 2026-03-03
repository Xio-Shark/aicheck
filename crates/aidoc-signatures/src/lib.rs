use std::collections::HashSet;

use aidoc_core::{Category, EnvironmentSnapshot, RuleHit, ToolVersion};

#[derive(Clone)]
struct Rule {
    id: &'static str,
    category: Category,
    title: &'static str,
    patterns: &'static [&'static str],
    verify_commands: &'static [&'static str],
    cause_en: &'static str,
    cause_zh: &'static str,
    fix_suggestions_en: &'static [&'static str],
    fix_suggestions_zh: &'static [&'static str],
}

const EMPTY_HINTS: &[&str] = &[];

static RULES: &[Rule] = &[
    Rule {
        id: "python_not_found",
        category: Category::Path,
        title: "Python executable not found",
        patterns: &["python: command not found", "'python' is not recognized"],
        verify_commands: &["which python", "where python"],
        cause_en: "Python is not on PATH or not installed in current shell.",
        cause_zh: "当前 Shell 中 Python 未安装或未进入 PATH。",
        fix_suggestions_en: &[
            "Install Python 3.x and reopen terminal/IDE.",
            "Ensure python executable directory is in PATH.",
            "Configure the IDE interpreter to the installed Python path.",
        ],
        fix_suggestions_zh: &[
            "安装 Python 3.x 后重启终端与 IDE。",
            "确保 python 可执行目录已加入 PATH。",
            "在 IDE 中将解释器显式设置为已安装路径。",
        ],
    },
    Rule {
        id: "pip_not_found",
        category: Category::Path,
        title: "pip executable not found",
        patterns: &["pip: command not found", "'pip' is not recognized"],
        verify_commands: &["python -m pip -V", "which pip", "where pip"],
        cause_en: "pip entrypoint is missing or points to a removed interpreter.",
        cause_zh: "pip 入口缺失，或关联解释器已失效。",
        fix_suggestions_en: &[
            "Use `python -m ensurepip --upgrade` to bootstrap pip.",
            "Use `python -m pip` instead of bare `pip` in scripts.",
        ],
        fix_suggestions_zh: &[
            "使用 `python -m ensurepip --upgrade` 初始化 pip。",
            "脚本中优先使用 `python -m pip`，避免依赖裸 `pip`。",
        ],
    },
    Rule {
        id: "npm_not_found",
        category: Category::Path,
        title: "npm executable not found",
        patterns: &["npm: command not found", "'npm' is not recognized"],
        verify_commands: &["node -v", "which npm", "where npm"],
        cause_en: "Node.js runtime or npm shim is not available in PATH.",
        cause_zh: "Node.js 或 npm shim 未进入 PATH。",
        fix_suggestions_en: EMPTY_HINTS,
        fix_suggestions_zh: EMPTY_HINTS,
    },
    Rule {
        id: "gcc_not_found",
        category: Category::Toolchain,
        title: "C compiler not found",
        patterns: &["gcc: command not found", "'gcc' is not recognized"],
        verify_commands: &["gcc --version", "clang --version", "cc --version"],
        cause_en: "C compiler is missing or not available in current PATH.",
        cause_zh: "C 编译器缺失，或当前 PATH 中不可用。",
        fix_suggestions_en: &[
            "Install build-essential (Linux) or Build Tools/MSVC (Windows).",
            "Reopen IDE after installation so PATH is refreshed.",
        ],
        fix_suggestions_zh: &[
            "安装 build-essential（Linux）或 Build Tools/MSVC（Windows）。",
            "安装后重启 IDE，使 PATH 生效。",
        ],
    },
    Rule {
        id: "gpp_not_found",
        category: Category::Toolchain,
        title: "C++ compiler not found",
        patterns: &["g++: command not found", "'g++' is not recognized"],
        verify_commands: &["g++ --version", "clang++ --version", "c++ --version"],
        cause_en: "C++ compiler is missing or not available in current PATH.",
        cause_zh: "C++ 编译器缺失，或当前 PATH 中不可用。",
        fix_suggestions_en: &[
            "Install g++/clang++ and make sure compiler bin is in PATH.",
            "Configure C/C++ extension compilerPath explicitly in IDE settings.",
        ],
        fix_suggestions_zh: &[
            "安装 g++/clang++ 并确保编译器 bin 目录进入 PATH。",
            "在 IDE 设置中显式配置 C/C++ 编译器路径。",
        ],
    },
    Rule {
        id: "python_header_missing",
        category: Category::Dependency,
        title: "Python development headers missing",
        patterns: &[
            "python.h: no such file or directory",
            "cannot open include file: 'python.h'",
        ],
        verify_commands: &[
            "python -c \"import sysconfig; print(sysconfig.get_config_var('INCLUDEPY'))\"",
        ],
        cause_en: "Python runtime exists but development headers are missing.",
        cause_zh: "已安装 Python 运行时，但缺少开发头文件。",
        fix_suggestions_en: &[
            "Install python-dev/python3-dev package.",
            "Use the same Python interpreter for build and IDE.",
        ],
        fix_suggestions_zh: &[
            "安装 python-dev 或 python3-dev 包。",
            "确保构建与 IDE 使用同一解释器。",
        ],
    },
    Rule {
        id: "cpp_standard_headers_missing",
        category: Category::Dependency,
        title: "C++ standard headers missing in compiler environment",
        patterns: &[
            "fatal error: iostream: no such file or directory",
            "cannot open source file \"iostream\"",
        ],
        verify_commands: &["g++ -v", "clang++ -v"],
        cause_en: "Compiler toolchain or include search path is incomplete.",
        cause_zh: "编译器工具链或头文件搜索路径不完整。",
        fix_suggestions_en: &[
            "Install full C++ toolchain (g++ or clang++ with standard library).",
            "Check IDE includePath and compilerPath configuration.",
        ],
        fix_suggestions_zh: &[
            "安装完整 C++ 工具链（g++ 或 clang++ 与标准库）。",
            "检查 IDE 的 includePath 与 compilerPath 配置。",
        ],
    },
    Rule {
        id: "cmake_compiler_not_set",
        category: Category::Version,
        title: "CMake cannot find C/C++ compiler",
        patterns: &[
            "cmake_c_compiler not set",
            "cmake_cxx_compiler not set",
            "no c compiler could be found",
        ],
        verify_commands: &["cmake --version", "echo $CC", "echo $CXX"],
        cause_en: "CMake cannot resolve compiler from PATH or CC/CXX.",
        cause_zh: "CMake 无法从 PATH 或 CC/CXX 解析编译器。",
        fix_suggestions_en: &[
            "Set CC/CXX explicitly to valid compiler binaries.",
            "Run CMake from a shell where compiler PATH is initialized.",
        ],
        fix_suggestions_zh: &[
            "将 CC/CXX 显式设置为有效编译器路径。",
            "在已初始化编译器 PATH 的终端执行 CMake。",
        ],
    },
    Rule {
        id: "ide_interpreter_not_selected",
        category: Category::Path,
        title: "IDE interpreter or compiler profile is not configured",
        patterns: &[
            "no python interpreter selected",
            "python interpreter is invalid",
            "unable to resolve configuration with compilerpath",
        ],
        verify_commands: &["which python", "where python", "which g++", "where g++"],
        cause_en: "IDE process is using a different environment than terminal.",
        cause_zh: "IDE 进程使用的环境与终端不一致。",
        fix_suggestions_en: &[
            "Configure interpreter/compiler path in IDE settings explicitly.",
            "Restart IDE from a terminal that already has the right PATH.",
        ],
        fix_suggestions_zh: &[
            "在 IDE 设置中显式配置解释器/编译器路径。",
            "从已具备正确 PATH 的终端启动 IDE。",
        ],
    },
    Rule {
        id: "certificate_verify_failed",
        category: Category::Cert,
        title: "TLS certificate verification failed",
        patterns: &["certificate_verify_failed", "x509", "ssl: certificate"],
        verify_commands: &["curl -I https://pypi.org", "curl -I https://github.com"],
        cause_en: "Local trust store or TLS interception causes certificate validation failure.",
        cause_zh: "本地证书信任链异常或被代理劫持导致 TLS 校验失败。",
        fix_suggestions_en: EMPTY_HINTS,
        fix_suggestions_zh: EMPTY_HINTS,
    },
    Rule {
        id: "proxy_connection_refused",
        category: Category::Proxy,
        title: "Proxy endpoint refused connection",
        patterns: &["proxy error", "connection refused", "proxyconnect"],
        verify_commands: &["echo $HTTP_PROXY", "netsh winhttp show proxy"],
        cause_en: "Proxy endpoint is unreachable or stale in environment/config.",
        cause_zh: "代理地址不可达或配置残留。",
        fix_suggestions_en: EMPTY_HINTS,
        fix_suggestions_zh: EMPTY_HINTS,
    },
    Rule {
        id: "permission_denied",
        category: Category::Permission,
        title: "Permission denied",
        patterns: &["permission denied", "eacces", "operation not permitted"],
        verify_commands: &["id", "whoami /all", "ls -ld ."],
        cause_en: "Current user lacks required permissions for target path or action.",
        cause_zh: "当前用户对目标路径或动作权限不足。",
        fix_suggestions_en: EMPTY_HINTS,
        fix_suggestions_zh: EMPTY_HINTS,
    },
    Rule {
        id: "git_auth_failed",
        category: Category::Dependency,
        title: "Git authentication failed",
        patterns: &[
            "authentication failed",
            "repository not found",
            "fatal: could not read",
        ],
        verify_commands: &["git config --list --show-origin", "git remote -v"],
        cause_en: "Git credentials are missing, expired, or mismatched with remote URL.",
        cause_zh: "Git 凭据缺失、过期或与远端地址不匹配。",
        fix_suggestions_en: EMPTY_HINTS,
        fix_suggestions_zh: EMPTY_HINTS,
    },
    Rule {
        id: "docker_daemon_unreachable",
        category: Category::Dependency,
        title: "Docker daemon unreachable",
        patterns: &[
            "cannot connect to the docker daemon",
            "is the docker daemon running",
        ],
        verify_commands: &["docker version", "docker info"],
        cause_en: "Docker daemon is stopped or current user cannot access docker socket.",
        cause_zh: "Docker daemon 未运行，或当前用户无权访问 docker socket。",
        fix_suggestions_en: EMPTY_HINTS,
        fix_suggestions_zh: EMPTY_HINTS,
    },
    Rule {
        id: "cargo_linker_missing",
        category: Category::Toolchain,
        title: "Rust linker/toolchain issue",
        patterns: &[
            "linker",
            "ld: cannot find",
            "failed to run custom build command",
        ],
        verify_commands: &["rustc -V", "cargo -V", "which cc", "ldd --version"],
        cause_en: "Required linker/build dependency is absent or misconfigured.",
        cause_zh: "链接器或构建依赖缺失，或工具链配置错误。",
        fix_suggestions_en: EMPTY_HINTS,
        fix_suggestions_zh: EMPTY_HINTS,
    },
    Rule {
        id: "java_home_invalid",
        category: Category::Version,
        title: "JAVA_HOME invalid",
        patterns: &[
            "java_home",
            "javac: command not found",
            "no java runtime present",
        ],
        verify_commands: &["java -version", "javac -version", "echo $JAVA_HOME"],
        cause_en: "JAVA_HOME points to invalid location or JDK tools are missing.",
        cause_zh: "JAVA_HOME 指向无效目录，或 JDK 工具缺失。",
        fix_suggestions_en: EMPTY_HINTS,
        fix_suggestions_zh: EMPTY_HINTS,
    },
    Rule {
        id: "wsl_path_mismatch",
        category: Category::Wsl,
        title: "WSL path mismatch",
        patterns: &["/mnt/c/", "wsl", "windows path"],
        verify_commands: &["uname -a", "echo $PATH", "which python"],
        cause_en: "Windows and Linux path/toolchain contexts are mixed.",
        cause_zh: "Windows 与 Linux 的路径或工具链上下文混用。",
        fix_suggestions_en: EMPTY_HINTS,
        fix_suggestions_zh: EMPTY_HINTS,
    },
    Rule {
        id: "dns_resolution_failed",
        category: Category::Network,
        title: "DNS resolution failed",
        patterns: &[
            "temporary failure in name resolution",
            "could not resolve host",
            "name or service not known",
        ],
        verify_commands: &[
            "resolvectl status",
            "nslookup github.com",
            "curl -I https://github.com",
        ],
        cause_en: "DNS resolver is unavailable or incorrectly configured.",
        cause_zh: "DNS 解析器不可用或配置错误。",
        fix_suggestions_en: EMPTY_HINTS,
        fix_suggestions_zh: EMPTY_HINTS,
    },
];

pub fn match_signatures(text: &str) -> Vec<RuleHit> {
    let lower = text.to_lowercase();
    let mut hits: Vec<RuleHit> = Vec::new();

    for rule in RULES {
        let mut hit_count = 0usize;
        for pattern in rule.patterns {
            if lower.contains(pattern) {
                hit_count += 1;
            }
        }

        if hit_count == 0 {
            continue;
        }

        let confidence = (0.65 + (hit_count as f32 - 1.0) * 0.12).clamp(0.65, 0.97);
        let evidence = extract_evidence(&lower, text, rule.patterns, 6);
        hits.push(to_rule_hit(rule, confidence, evidence));
    }

    hits.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));
    hits
}

pub fn detect_environment_issues(snapshot: &EnvironmentSnapshot) -> Vec<RuleHit> {
    let mut hits = Vec::new();
    let tool_names = collect_tool_names(&snapshot.toolchains);

    if !has_any_tool(&tool_names, &["python", "python3"]) {
        hits.push(build_env_hit(
            "dev_python_missing",
            Category::Toolchain,
            0.93,
            "Python runtime not detected",
            "Python executable is missing from current environment PATH.",
            "当前环境 PATH 未检测到 Python 可执行文件。",
            vec![
                format!("os={}", snapshot.os),
                format!("shell={:?}", snapshot.shell),
            ],
            vec![
                "python --version",
                "python3 --version",
                "which python",
                "where python",
            ],
            vec![
                "Install Python 3.x and reopen IDE/terminal.",
                "Set IDE interpreter to the installed Python executable.",
            ],
            vec![
                "安装 Python 3.x 后重启 IDE 与终端。",
                "在 IDE 中将解释器设置为已安装 Python 路径。",
            ],
        ));
    }

    if !has_any_tool(&tool_names, &["pip", "pip3"])
        && has_any_tool(&tool_names, &["python", "python3"])
    {
        hits.push(build_env_hit(
            "dev_pip_missing",
            Category::Dependency,
            0.77,
            "pip command not detected",
            "Python exists but pip entrypoint is missing from PATH.",
            "检测到 Python，但 PATH 中缺少 pip 入口。",
            vec!["python detected".to_string()],
            vec!["python -m ensurepip --upgrade", "python -m pip -V"],
            vec![
                "Bootstrap pip with python -m ensurepip --upgrade.",
                "Use python -m pip in build scripts to avoid PATH shim issues.",
            ],
            vec![
                "使用 python -m ensurepip --upgrade 初始化 pip。",
                "在构建脚本中优先使用 python -m pip，避免 PATH shim 问题。",
            ],
        ));
    }

    if !has_any_tool(&tool_names, &["gcc", "clang", "cc", "cl"]) {
        hits.push(build_env_hit(
            "dev_c_compiler_missing",
            Category::Toolchain,
            0.91,
            "C compiler not detected",
            "No C compiler (gcc/clang/cc/cl) found in current PATH.",
            "当前 PATH 未检测到 C 编译器（gcc/clang/cc/cl）。",
            vec![format!("toolchains={}", tool_names.len())],
            vec![
                "gcc --version",
                "clang --version",
                "cc --version",
                "where cl",
            ],
            vec![
                "Install build-essential or clang toolchain (Linux/macOS).",
                "Install Visual Studio Build Tools and Developer Command Prompt (Windows).",
            ],
            vec![
                "安装 build-essential 或 clang 工具链（Linux/macOS）。",
                "安装 Visual Studio Build Tools 并使用 Developer Command Prompt（Windows）。",
            ],
        ));
    }

    if !has_any_tool(&tool_names, &["g++", "clang++", "c++", "cl"]) {
        hits.push(build_env_hit(
            "dev_cpp_compiler_missing",
            Category::Toolchain,
            0.9,
            "C++ compiler not detected",
            "No C++ compiler (g++/clang++/c++/cl) found in current PATH.",
            "当前 PATH 未检测到 C++ 编译器（g++/clang++/c++/cl）。",
            vec![format!("toolchains={}", tool_names.len())],
            vec![
                "g++ --version",
                "clang++ --version",
                "c++ --version",
                "where cl",
            ],
            vec![
                "Install C++ compiler package and standard library headers.",
                "Set explicit compilerPath in IDE C/C++ extension settings.",
            ],
            vec![
                "安装 C++ 编译器与标准库头文件。",
                "在 IDE C/C++ 扩展中显式设置 compilerPath。",
            ],
        ));
    }

    if !has_any_tool(&tool_names, &["cmake", "make", "ninja"]) {
        hits.push(build_env_hit(
            "dev_build_tool_missing",
            Category::Dependency,
            0.79,
            "Build orchestrator not detected",
            "No cmake/make/ninja command found. Native builds may fail.",
            "未检测到 cmake/make/ninja，原生构建可能失败。",
            vec![format!("toolchains={}", tool_names.len())],
            vec!["cmake --version", "make --version", "ninja --version"],
            vec![
                "Install cmake and one build backend (make or ninja).",
                "Reopen IDE to refresh PATH after installation.",
            ],
            vec![
                "安装 cmake 与至少一种构建后端（make 或 ninja）。",
                "安装后重启 IDE 以刷新 PATH。",
            ],
        ));
    }

    if should_flag_ide_env_mismatch(snapshot) {
        hits.push(build_env_hit(
            "ide_environment_mismatch",
            Category::Path,
            0.82,
            "Terminal and IDE environment mismatch",
            "PATH content suggests IDE and shell may be using different runtime contexts.",
            "PATH 内容显示 IDE 与 Shell 可能处于不同运行时上下文。",
            snapshot.path_preview.iter().take(4).cloned().collect(),
            vec![
                "echo $PATH",
                "which python",
                "which gcc",
                "where python",
                "where cl",
            ],
            vec![
                "Start IDE from the same terminal where toolchain works.",
                "Set interpreter/compiler path explicitly in IDE settings.",
                "Avoid mixing WSL and Windows toolchain paths in one profile.",
            ],
            vec![
                "从已能识别工具链的同一终端启动 IDE。",
                "在 IDE 中显式配置解释器/编译器路径。",
                "避免在同一配置中混用 WSL 与 Windows 路径。",
            ],
        ));
    }

    hits.sort_by(|a, b| b.confidence.total_cmp(&a.confidence));
    hits
}

fn to_rule_hit(rule: &Rule, confidence: f32, evidence: Vec<String>) -> RuleHit {
    RuleHit {
        id: rule.id.to_string(),
        category: rule.category.clone(),
        confidence,
        title: rule.title.to_string(),
        cause_en: rule.cause_en.to_string(),
        cause_zh: rule.cause_zh.to_string(),
        evidence,
        verify_commands: rule
            .verify_commands
            .iter()
            .map(|value| (*value).to_string())
            .collect(),
        fix_suggestions_en: rule
            .fix_suggestions_en
            .iter()
            .map(|value| (*value).to_string())
            .collect(),
        fix_suggestions_zh: rule
            .fix_suggestions_zh
            .iter()
            .map(|value| (*value).to_string())
            .collect(),
    }
}

fn build_env_hit(
    id: &str,
    category: Category,
    confidence: f32,
    title: &str,
    cause_en: &str,
    cause_zh: &str,
    evidence: Vec<String>,
    verify_commands: Vec<&str>,
    fix_suggestions_en: Vec<&str>,
    fix_suggestions_zh: Vec<&str>,
) -> RuleHit {
    RuleHit {
        id: id.to_string(),
        category,
        confidence,
        title: title.to_string(),
        cause_en: cause_en.to_string(),
        cause_zh: cause_zh.to_string(),
        evidence,
        verify_commands: verify_commands
            .iter()
            .map(|item| item.to_string())
            .collect(),
        fix_suggestions_en: fix_suggestions_en
            .iter()
            .map(|item| item.to_string())
            .collect(),
        fix_suggestions_zh: fix_suggestions_zh
            .iter()
            .map(|item| item.to_string())
            .collect(),
    }
}

fn collect_tool_names(tools: &[ToolVersion]) -> HashSet<String> {
    tools
        .iter()
        .map(|item| item.name.to_ascii_lowercase())
        .collect()
}

fn has_any_tool(tool_names: &HashSet<String>, names: &[&str]) -> bool {
    names.iter().any(|name| tool_names.contains(*name))
}

fn should_flag_ide_env_mismatch(snapshot: &EnvironmentSnapshot) -> bool {
    if snapshot.path_preview.is_empty() {
        return true;
    }

    let os = snapshot.os.to_ascii_lowercase();
    let has_windows_segment = snapshot.path_preview.iter().any(|segment| {
        let s = segment.to_ascii_lowercase();
        s.contains("\\windows\\") || s.contains("/mnt/c/windows")
    });
    let has_linux_segment = snapshot.path_preview.iter().any(|segment| {
        let s = segment.to_ascii_lowercase();
        s.contains("/usr/bin") || s.contains("/usr/local/bin")
    });

    if os == "windows" && has_linux_segment {
        return true;
    }
    if os == "linux" && has_windows_segment {
        return true;
    }
    false
}

fn extract_evidence(
    lower_text: &str,
    original_text: &str,
    patterns: &[&str],
    max_lines: usize,
) -> Vec<String> {
    let original_lines: Vec<&str> = original_text.lines().collect();
    let lower_lines: Vec<&str> = lower_text.lines().collect();

    let mut result = Vec::new();
    for (idx, line) in lower_lines.iter().enumerate() {
        if patterns.iter().any(|pattern| line.contains(pattern)) {
            if let Some(raw) = original_lines.get(idx) {
                result.push((*raw).to_string());
            }
            if result.len() >= max_lines {
                break;
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use aidoc_core::{EnvironmentSnapshot, ProxySnapshot, ToolVersion};

    use super::{detect_environment_issues, match_signatures};

    #[test]
    fn should_match_python_not_found() {
        let log = "bash: python: command not found";
        let hits = match_signatures(log);
        assert!(!hits.is_empty());
        assert_eq!(hits[0].id, "python_not_found");
    }

    #[test]
    fn should_match_all_builtin_rules_with_fixtures() {
        let fixtures = vec![
            ("pip: command not found", "pip_not_found"),
            ("npm: command not found", "npm_not_found"),
            ("gcc: command not found", "gcc_not_found"),
            ("g++: command not found", "gpp_not_found"),
            (
                "fatal error: Python.h: No such file or directory",
                "python_header_missing",
            ),
            (
                "fatal error: iostream: No such file or directory",
                "cpp_standard_headers_missing",
            ),
            ("CMAKE_C_COMPILER not set", "cmake_compiler_not_set"),
            ("No Python interpreter selected", "ide_interpreter_not_selected"),
            ("ssl: certificate verify failed", "certificate_verify_failed"),
            ("proxy error: connection refused", "proxy_connection_refused"),
            ("EACCES: permission denied", "permission_denied"),
            (
                "fatal: Authentication failed for https://example.com/repo.git",
                "git_auth_failed",
            ),
            (
                "Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?",
                "docker_daemon_unreachable",
            ),
            (
                "ld: cannot find -lssl, failed to run custom build command",
                "cargo_linker_missing",
            ),
            ("no java runtime present, JAVA_HOME is invalid", "java_home_invalid"),
            ("wsl windows path mismatch: /mnt/c/Windows", "wsl_path_mismatch"),
            (
                "curl: (6) Could not resolve host: github.com",
                "dns_resolution_failed",
            ),
        ];

        for (log, expected) in fixtures {
            let hits = match_signatures(log);
            assert!(
                !hits.is_empty(),
                "fixture should hit at least one rule: {log}"
            );
            assert_eq!(
                hits[0].id, expected,
                "unexpected top hit for fixture: {log}"
            );
        }
    }

    #[test]
    fn should_detect_missing_prerequisites_from_snapshot() {
        let snapshot = EnvironmentSnapshot {
            os: "linux".to_string(),
            arch: "x86_64".to_string(),
            shell: Some("bash".to_string()),
            elevated: false,
            path_preview: vec!["/usr/bin".to_string()],
            toolchains: vec![ToolVersion {
                name: "git".to_string(),
                version: "git version".to_string(),
            }],
            proxy: ProxySnapshot::default(),
            network: Vec::new(),
        };

        let hits = detect_environment_issues(&snapshot);
        let ids: HashSet<String> = hits.iter().map(|item| item.id.clone()).collect();
        assert!(ids.contains("dev_python_missing"));
        assert!(ids.contains("dev_c_compiler_missing"));
        assert!(ids.contains("dev_cpp_compiler_missing"));
    }

    #[test]
    fn should_detect_environment_mismatch() {
        let snapshot = EnvironmentSnapshot {
            os: "linux".to_string(),
            arch: "x86_64".to_string(),
            shell: Some("bash".to_string()),
            elevated: false,
            path_preview: vec![
                "/usr/bin".to_string(),
                "/mnt/c/Windows/System32".to_string(),
            ],
            toolchains: Vec::new(),
            proxy: ProxySnapshot::default(),
            network: Vec::new(),
        };

        let hits = detect_environment_issues(&snapshot);
        assert!(hits
            .iter()
            .any(|item| item.id == "ide_environment_mismatch"));
    }

    use std::collections::HashSet;
}
