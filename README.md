# chat-cli

一个简洁的命令行工具，用于从标准输入读取文本（例如 `git diff`），
通过可配置的提示模板渲染后，调用兼容 OpenAI 的聊天补全接口，
并将模型输出打印到标准输出，便于与其他命令进行管道组合。

## 特性
- 读取 stdin 内容并注入到模板变量 `diff` 中
- 使用 Tera（Jinja2 风格）模板渲染提示词
- 兼容 OpenAI Chat Completions API（可指向本地/自建服务，如 Ollama）
- 通过 YAML 文件配置 `base_url`、`model`、`api_key`、`temperature`、`max_tokens`
- 使用 `tracing` 输出结构化日志到 stderr，不影响 stdout 管道

## 安装与构建
- 依赖：`Rust` + `cargo`
- 构建：`cargo build --release`
- 可执行文件：`target/release/chat-cli`

## 快速开始
1) 准备模型配置，例如仓库中的 `ollama.yaml`（或见下方示例）
2) 准备提示模板，例如仓库中的 `commit-msg-gen.jinja2.j2`
3) 将输入通过管道传入，并指定配置与模板：

```bash
# 以生成提交信息为例（仅示意）
git diff --staged | target/release/chat-cli -m ollama.yaml -p commit-msg-gen.jinja2.j2
```

## 配置说明（YAML）
`model_config.rs` 中定义了以下字段：
- `base_url`：接口基础地址（例如 `https://api.openai.com/v1` 或 `http://localhost:11434/v1`）
- `api_key`：可选，非空时作为 `Authorization: Bearer <key>` 头发送
- `model`：模型名称（如 `gpt-4o-mini`、`llama3.1:latest`）
- `temperature`：默认 `0.7`
- `max_tokens`：默认 `100`

示例（Ollama 本地服务）：
```yaml
# ollama.yaml
base_url: "http://localhost:11434/v1"
api_key: ""            # Ollama 通常不需要
model: "llama3.1:latest"
temperature: 0.7
max_tokens: 256
```

示例（OpenAI）：
```yaml
# openai.yaml
base_url: "https://api.openai.com/v1"
api_key: "YOUR_OPENAI_API_KEY"
model: "gpt-4o-mini"
temperature: 0.7
max_tokens: 256
```

## 模板说明（Tera / Jinja2 风格）
- 工具将 stdin 内容注入到模板变量 `diff`
- 可使用常见的 Jinja2 语法（条件、循环、过滤器等）
- 示例文件：`commit-msg-gen.jinja2.j2`

简单示例：
```jinja2
# prompt.j2
请根据以下 diff 生成简洁的提交信息（英文）：
{{ diff }}
```

## CLI 参数
- `-m, --model <PATH>`：模型配置 YAML 文件路径
- `-p, --prompt <PATH>`：提示模板文件路径
- 其他参数会被忽略但保留在 `extra_args` 中（当前未使用）

运行示例：
```bash
echo "Hello" | target/release/chat-cli -m openai.yaml -p prompt.j2
```

## 日志与输出
- 日志使用 `tracing`，输出到 stderr，便于与其他命令管道配合
- 模型最终结果仅输出到 stdout（`println!`），可直接被下游命令消费

## 工作流示例：生成提交信息
```bash
# 将暂存区的变更作为上下文，生成提交信息
git diff --staged | target/release/chat-cli -m ollama.yaml -p commit-msg-gen.jinja2.j2 > COMMIT_MSG.txt
# 手动或脚本读取 COMMIT_MSG.txt 用于提交
```

## 依赖
- `clap`（命令行解析）
- `reqwest` + `tokio`（HTTP 客户端与异步运行时）
- `serde` + `serde_yaml`（配置解析）
- `tera`（模板渲染）
- `tracing` + `tracing-subscriber`（日志）
- `anyhow` / `thiserror`（错误处理）

## 常见问题
- 无输出或为空：检查模板是否正确渲染、`max_tokens` 是否过小、服务是否可用
- 401/403：若使用 OpenAI，确认 `api_key` 是否设置，或代理等网络配置
- 连接失败：确认 `base_url` 是否正确，服务是否启动（如 Ollama 的 `11434` 端口）

## 许可
未明确声明许可证，如需开源请自行补充。
