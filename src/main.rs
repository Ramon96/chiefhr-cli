mod api;
mod auth;
mod models;

use crate::api::ChiefClient;
use chrono::{Datelike, Local, NaiveDate};
use clap::{Parser, Subcommand};
use dotenvy::dotenv;
use inquire::Select;

#[derive(Parser)]
#[command(name = "chief")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        hours: f64,
        #[arg(short, long)]
        message: String,
    },
    Stats {
        #[arg(short, long)]
        project: Option<String>,
    },
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    let cli = Cli::parse();
    let base_url = "https://chief-hr.nl/api/hr/".to_string();

    let mut token = auth::get_stored_token();

    if token.is_some() {
        println!("⚡ Using cached session...");
    }

    loop {
        if token.is_none() {
            token = match auth::login_interactively("chief-hr.nl") {
                Ok(t) => Some(t),
                Err(e) => {
                    eprintln!("❌ Login Failed: {}", e);
                    return;
                }
            };
        }

        let client = ChiefClient::new(base_url.clone(), token.clone().unwrap());

        match &cli.command {
            Commands::Add { hours, message } => {
                println!("Fetching projects...");
                match client.get_projects().await {
                    Ok(projects) => {
                        let selection = Select::new("Select a project:", projects).prompt();
                        match selection {
                            Ok(project) => {
                                println!("\n🚀 SUCCESS!");
                                println!("--------------------------------");
                                println!("Selected Project: {} (ID: {})", project.name, project.id);
                                println!("Logging Hours:    {}", hours);
                                println!("Description:      {}", message);
                                println!("--------------------------------");
                            }
                            Err(_) => println!("Cancelled."),
                        }
                        break;
                    }
                    Err(e) => {
                        if handle_error(&e, &mut token) {
                            continue;
                        } else {
                            break;
                        }
                    }
                }
            }
            Commands::Stats { project } => {
                let today = Local::now().date_naive();
                let first_day = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap();
                let from_str = first_day.format("%Y-%m-%d").to_string();
                let to_str = today.format("%Y-%m-%d").to_string();

                println!("📊 Fetching data from {} to {}...", from_str, to_str);

                match client.get_time_entries(&from_str, &to_str).await {
                    Ok(entries) => {
                        // ✅ FIX: Removed "ref" from "Some(filter_str)"
                        let filtered_entries: Vec<_> = entries
                            .into_iter()
                            .filter(|e| match project {
                                Some(filter_str) => {
                                    if let Some(p) = &e.project {
                                        p.name.to_lowercase().contains(&filter_str.to_lowercase())
                                    } else {
                                        false
                                    }
                                }
                                None => true,
                            })
                            .collect();

                        let total_hours: f64 = filtered_entries.iter().map(|e| e.hours).sum();
                        let count = filtered_entries.len();

                        println!("\nDATE       | HOURS | PROJECT          | DESCRIPTION");
                        println!(
                            "----------------------------------------------------------------------"
                        );

                        for entry in filtered_entries {
                            let project_name = entry
                                .project
                                .as_ref()
                                .map(|p| p.name.as_str())
                                .unwrap_or("Unknown");

                            let desc = entry.description.unwrap_or_default();
                            let short_desc: String = desc.chars().take(30).collect();
                            let short_proj: String = project_name.chars().take(15).collect();

                            let date_display: String = entry.date.chars().take(10).collect();

                            println!(
                                "{} | {:>5.1} | {:<16} | {}",
                                date_display, entry.hours, short_proj, short_desc
                            );
                        }

                        println!(
                            "----------------------------------------------------------------------"
                        );
                        if let Some(p) = project {
                            println!("FILTER:     Containing '{}'", p);
                        }
                        println!("TOTAL:      {:.2} hours ({}) entries", total_hours, count);
                        break;
                    }
                    Err(e) => {
                        if handle_error(&e, &mut token) {
                            continue;
                        } else {
                            break;
                        }
                    }
                }
            }
        }
    }
}

fn handle_error(e: &Box<dyn std::error::Error>, token: &mut Option<String>) -> bool {
    let msg = e.to_string();
    if msg.contains("401") || msg.contains("Unauthorized") {
        println!("\n⛔ Session expired (401). Please re-login.");
        *token = None;
        return true;
    }
    eprintln!("❌ Error: {}", e);
    false
}
