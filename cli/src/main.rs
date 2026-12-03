use anyhow::Ok;
use clap::{Parser, Subcommand};
use holochain_types::{app::{AppBundleSource, RoleSettings}, prelude::{DnaModifiersOpt, YamlProperties}};
use std::{collections::HashMap, fs::File, io::BufReader, path::PathBuf};

use holochain_client::{
    AdminWebsocket, AllowedOrigins, AppWebsocket, AuthorizeSigningCredentialsPayload, CellInfo, ClientAgentSigner, ExternIO, InstallAppPayload, IssueAppAuthenticationTokenPayload, ZomeCallTarget
};

use event_integrity::Event;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command
}

#[derive(Subcommand)]
enum Command {
    Setup {
        admin_port: u16,
        happ: PathBuf,
        app_id: String,
        #[arg(long)]
        progenitor: Option<String>
    },
    Import {
        path: PathBuf,
        admin_port: u16,
        app_port: u16,
        app_id: String
    }
}

#[derive(Parser)]
struct Arguments {
    path: std::path::PathBuf,
    admin_port: u16,
    app_port: u16,
    app_id: String
}

async fn setup(
    admin_port: u16,
    happ: PathBuf,
    app_id: String,
    progenitor: Option<String>
) -> anyhow::Result<()> {
    let bundle = std::fs::read(&happ)?;

    let admin_ws = AdminWebsocket::connect(format!("127.0.0.1:{admin_port}"), None).await?;

    let agent_key = admin_ws.generate_agent_pub_key().await?;

    let progenitor = progenitor.unwrap_or_else(|| agent_key.to_string());

    let mut props = serde_yaml::Mapping::new();
    props.insert("progenitor".into(), progenitor.clone().into());
    let modifiers = DnaModifiersOpt::none().with_properties(YamlProperties::new(serde_yaml::Value::Mapping(props)));

    let role_settings = HashMap::from([(
        "holochain_ba".to_string(),
        RoleSettings::Provisioned {
            membrane_proof: None,
            modifiers: Some(modifiers),
            init_properties: None
        }
    )]);

    admin_ws
        .install_app(InstallAppPayload {
            source: AppBundleSource::Bytes(bundle.into()),
            agent_key: Some(agent_key.clone()),
            installed_app_id: Some(app_id.clone()),
            network_seed: None,
            roles_settings: Some(role_settings),
            ignore_genesis_failure: false
        })
    .await?;
    admin_ws.enable_app(app_id.clone()).await?;
    let app_port = admin_ws
        .attach_app_interface(0, None, AllowedOrigins::Any, None)
        .await?;

    println!("Agent key: {agent_key}");
    println!("Progenitor: {progenitor}");
    println!("App port: {app_port}");

    Ok(())
}

async fn import(
    path: PathBuf,
    admin_port: u16,
    app_port: u16,
    app_id: String
) -> anyhow::Result<()> {
    let file = File::open(path).expect("File could not be opened");
    let reader = BufReader::new(file);
    let event: Event = serde_json::from_reader(reader).expect("File could not be parsed");

    // Connect to the admin websocket
    let admin_ws = AdminWebsocket::connect(format!("127.0.0.1:{0}", admin_port), None).await?;

    // Get the auth token
    let issued = admin_ws
        .issue_app_auth_token(IssueAppAuthenticationTokenPayload::for_installed_app_id(app_id.clone())).await?;

    // Connect to the app websocket
    let signer = ClientAgentSigner::default();
    let app_ws = AppWebsocket::connect(
        format!("127.0.0.1:{0}", app_port),
        issued.token,
        signer.clone().into(),
        None
    ).await?;

    // Authorize signing credentials
    let app_info = app_ws.app_info().await?.expect("app not found");
    let (role_name, cells) = app_info.cell_info.iter().next().expect("no roles");
    let cell_id = match &cells[0] {
        CellInfo::Provisioned(c) => c.cell_id.clone(),
        _ => anyhow::bail!("first cell is not provisioned"),
    };

    let credentials = admin_ws
        .authorize_signing_credentials(AuthorizeSigningCredentialsPayload {
            cell_id: cell_id.clone(),
            functions: None, // None = allow all functions
        })
        .await?;
    signer.add_credentials(cell_id, credentials);

    // Create the event
    app_ws.call_zome(
        ZomeCallTarget::RoleName(role_name.clone()),
        "event".into(),
        "create_event".into(),
        ExternIO::encode(event)?
    )
    .await?;

    println!("Event imported successfully");
    Ok(()) 
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Setup { admin_port, happ, app_id, progenitor } => {
            setup(admin_port, happ, app_id, progenitor).await
        }
        Command::Import { path, admin_port, app_port, app_id } => {
            import(path, admin_port, app_port, app_id).await
        }
    }
}
