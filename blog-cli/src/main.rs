use std::{error::Error, fs, io, process::ExitCode};

use blog_client::{BlogClient, Post, Transport};
use clap::{Parser, Subcommand};

const TOKEN_FILE: &str = ".blog_token";

#[derive(Parser)]
#[command(version, about = "Command-line client for the blog")]
struct Cli {
    #[arg(long, global = true)]
    grpc: bool,
    #[arg(long, global = true)]
    server: Option<String>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Register a user")]
    Register {
        #[arg(long)]
        username: String,
        #[arg(long)]
        email: String,
        #[arg(long)]
        password: String,
    },
    #[command(about = "Log in to your account")]
    Login {
        #[arg(long)]
        username: String,
        #[arg(long)]
        password: String,
    },
    #[command(about = "Create a post")]
    Create {
        #[arg(long)]
        title: String,
        #[arg(long)]
        content: String,
    },
    #[command(about = "Show a post by ID")]
    Get {
        #[arg(long)]
        id: i64,
    },
    #[command(about = "Update a post's title or content")]
    Update {
        #[arg(long)]
        id: i64,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        content: Option<String>,
    },
    #[command(about = "Delete a post by ID")]
    Delete {
        #[arg(long)]
        id: i64,
    },
    #[command(about = "List posts with pagination")]
    List {
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        offset: Option<u32>,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    match run(Cli::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    let transport = if cli.grpc {
        Transport::Grpc(
            cli.server
                .unwrap_or_else(|| "http://localhost:50051".to_owned()),
        )
    } else {
        Transport::Http(
            cli.server
                .unwrap_or_else(|| "http://localhost:8080".to_owned()),
        )
    };
    let mut client = BlogClient::new(transport).await?;

    if matches!(
        &cli.command,
        Commands::Create { .. } | Commands::Update { .. } | Commands::Delete { .. }
    ) {
        match fs::read_to_string(TOKEN_FILE) {
            Ok(token) => client.set_token(token.trim().to_owned()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!("Failed to read {TOKEN_FILE}: {error}").into());
            }
        }
    }

    match cli.command {
        Commands::Register {
            username,
            email,
            password,
        } => {
            let response = client.register(&username, &email, &password).await?;
            save_token(&response.token)?;
            println!("Registered user {}.", response.user.username);
        }
        Commands::Login { username, password } => {
            let response = client.login(&username, &password).await?;
            save_token(&response.token)?;
            println!("Logged in as {}.", response.user.username);
        }
        Commands::Create { title, content } => {
            let post = client.create_post(&title, &content).await?;
            println!("Post created.");
            print_post(&post);
        }
        Commands::Get { id } => {
            let post = client.get_post(id).await?;
            print_post(&post);
        }
        Commands::Update { id, title, content } => {
            let post = client
                .update_post(id, title.as_deref(), content.as_deref())
                .await?;
            println!("Post updated.");
            print_post(&post);
        }
        Commands::Delete { id } => {
            client.delete_post(id).await?;
            println!("Post {id} deleted.");
        }
        Commands::List { limit, offset } => {
            let page = client.list_posts(limit, offset.unwrap_or_default()).await?;
            println!(
                "Total posts: {}, limit: {}, offset: {}",
                page.total, page.limit, page.offset
            );
            for post in &page.posts {
                println!();
                print_post(post);
            }
        }
    }

    Ok(())
}

fn save_token(token: &str) -> Result<(), String> {
    fs::write(TOKEN_FILE, token).map_err(|error| format!("Failed to save {TOKEN_FILE}: {error}"))
}

fn print_post(post: &Post) {
    println!("Post {} — {}", post.id, post.title);
    println!("Author ID: {}", post.author_id);
    println!("Created: {}", post.created_at);
    println!("Updated: {}", post.updated_at);
    println!("{}", post.content);
}
