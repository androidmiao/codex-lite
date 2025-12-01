// frontend-cli/src/main.rs
use codex_lite_core::{
    core::{CoreEngine, CoreOp, DefaultCoreEngine},
    model::ModelClient,
    tools::ToolRuntime,
};
use std::io::{self, Write};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // TODO: 建立實際的 model client，例如 OpenAiModelClient
    let model_client = /* ... */ todo!();

    // 建 core
    let mut core = DefaultCoreEngine::new("session-1", model_client);

    // TODO: 建 tool runtime（Sandbox + MCP）
    let mut tool_runtime: Box<dyn ToolRuntime> = /* ... */ todo!();

    // 把 tools 登記給 core
    core.set_tools(tool_runtime.tool_specs());

    // 簡單 REPL
    let stdin = io::stdin();
    loop {
        print!("> ");
        io::stdout().flush()?;
        let mut line = String::new();
        if stdin.read_line(&mut line)? == 0 {
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "/exit" {
            break;
        }

        // 丟給 core
        let events = core.handle_op(CoreOp::UserMessage(line.to_string())).await?;
        process_events(&mut core, &mut *tool_runtime, events).await?;
    }

    Ok(())
}

async fn process_events<E: CoreEngine, R: ToolRuntime>(
    core: &mut E,
    runtime: &mut R,
    mut events: Vec<codex_lite_core::core::CoreEvent>,
) -> anyhow::Result<()> {
    use codex_lite_core::core::CoreEvent::*;

    while let Some(ev) = events.pop() {
        match ev {
            ModelThinking => {
                eprintln!("[thinking...]");
            }
            AssistantMessageChunk(text) => {
                print!("{text}");
            }
            ToolCall(call) => {
                eprintln!("\n[tool] {} {:?}", call.tool_name, call.args);
                let result = runtime.execute(call).await?;
                let more = core
                    .handle_op(CoreOp::ToolResult(result))
                    .await?;
                events.extend(more);
            }
            TurnDone => {
                println!();
                break;
            }
        }
    }
    Ok(())
}