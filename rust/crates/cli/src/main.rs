use clap::{Parser, Subcommand};
use suparagent_api::{serve, AppState};
use suparagent_store::Store;
use std::net::SocketAddr;

#[derive(Parser)]
#[command(name = "suparagent", about = "Suparagent — Rust backend")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Run the HTTP API server
    Serve {
        #[arg(long, default_value = "127.0.0.1:8080")]
        addr: String,
    },
    /// Demo: create an agent, thread, turn and approval in memory
    Demo,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Serve { addr } => {
            let addr: SocketAddr = addr.parse()?;
            let state = AppState { store: Store::new() };
            tracing::info!("suparagent listening on {}", addr);
            serve(state, addr).await?;
        }
        Cmd::Demo => {
            let store = Store::new();
            let mut agent = suparagent_core::Agent::new("demo-owner", "Chief of Staff", "/tmp/ws");
            agent.role = "lead".into();
            let agent = store.create_agent(agent)?;
            let thread = store.create_thread(suparagent_core::Thread::new(agent.id, "demo-owner", "Daily briefing"))?;
            store.add_turn(thread.id, suparagent_core::TurnRole::User, "Prepare the briefing")?;
            let approval = store.create_approval(suparagent_core::Approval::new(agent.id, Some(thread.id), "Send briefing to Slack"))?;
            println!("agent:   {}", agent.name);
            println!("thread:  {}", thread.title);
            println!("approval: {} ({:?})", approval.action_summary, approval.status);
        }
    }
    Ok(())
}

