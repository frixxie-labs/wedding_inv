use std::{fs::File, path::PathBuf};

use anyhow::{Context, bail};
use clap::{Args, Parser, Subcommand};
use sqlx::{PgPool, postgres::PgPoolOptions};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use wedding::{
    events, exports,
    guests::{self, GuestEdit, NewGuest},
    invitations::Token,
    reports,
    rsvp::Attendance,
};

/// Admin tool for the wedding invitation. Connects directly to the database;
/// in production, point it at the shared homelab PostgreSQL.
#[derive(Parser)]
#[command(about, version)]
struct Cli {
    #[arg(long, env = "DATABASE_URL", hide_env_values = true, global = true)]
    database_url: Option<String>,
    /// Base URL used to print invitation links.
    #[arg(
        long,
        env = "PUBLIC_BASE_URL",
        default_value = "http://localhost:5173",
        global = true
    )]
    base_url: String,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check that the database is reachable.
    Ping,
    /// Apply pending database migrations.
    Migrate,
    /// Invitation groups and their private links.
    #[command(subcommand)]
    Group(GroupCmd),
    /// Guests within a group.
    #[command(subcommand)]
    Guest(GuestCmd),
    /// Events and RSVP deadlines.
    #[command(subcommand)]
    Event(EventCmd),
    /// Inspect and correct answers.
    #[command(subcommand)]
    Rsvp(RsvpCmd),
    /// Every guest with their status per event.
    Responses {
        #[arg(long)]
        event: Option<String>,
        #[arg(long, value_parser = parse_attendance)]
        status: Option<Attendance>,
        /// Only guests with dietary requirements.
        #[arg(long)]
        dietary: bool,
    },
    /// Counts per event and status.
    Summary,
    /// Import groups and guests from CSV (group,guest,events,dietary,note).
    Import { file: PathBuf },
    /// Write the guest list to an .xlsx workbook.
    Export {
        path: PathBuf,
        /// Only attending guests' names and dietary requirements, for the venue.
        #[arg(long)]
        dietary: bool,
    },
}

#[derive(Subcommand)]
enum GroupCmd {
    List,
    /// Create a group and print its link (shown only once).
    Create {
        label: String,
        /// Guest names.
        #[arg(long = "guest", required = true)]
        guests: Vec<String>,
        /// Events every guest is invited to.
        #[arg(long = "event", default_values = ["day1", "day2"])]
        events: Vec<String>,
    },
    /// Issue a new link; the old one stops working. Also un-revokes.
    Rotate {
        label: String,
    },
    /// Set the group's greeting to the couple (empty clears it).
    Note {
        label: String,
        note: String,
    },
    /// Make the link stop working.
    Revoke {
        label: String,
    },
    Rename {
        label: String,
        new_label: String,
    },
    /// Allow the group to change answers after the deadline.
    Reopen {
        label: String,
    },
    /// Undo `reopen`.
    Close {
        label: String,
    },
    /// Delete the group, its guests and their answers.
    Remove {
        label: String,
        #[command(flatten)]
        confirm: Confirm,
    },
}

#[derive(Subcommand)]
enum GuestCmd {
    Add {
        group: String,
        name: String,
        #[arg(long = "event", default_values = ["day1", "day2"])]
        events: Vec<String>,
    },
    Edit {
        group: String,
        name: String,
        #[arg(long)]
        rename: Option<String>,
        #[arg(long)]
        dietary: Option<String>,
    },
    Move {
        group: String,
        name: String,
        to: String,
    },
    Invite {
        group: String,
        name: String,
        event: String,
    },
    /// Remove an event invitation, including any answer.
    Uninvite {
        group: String,
        name: String,
        event: String,
        #[command(flatten)]
        confirm: Confirm,
    },
    Remove {
        group: String,
        name: String,
        #[command(flatten)]
        confirm: Confirm,
    },
}

#[derive(Subcommand)]
enum EventCmd {
    List,
    /// Set the RSVP deadline (RFC 3339, e.g. 2027-04-30T23:59:00+02:00) or `none`.
    SetDeadline {
        event: String,
        deadline: String,
    },
}

#[derive(Subcommand)]
enum RsvpCmd {
    /// Correct one answer (pending, attending or declined).
    Set {
        group: String,
        name: String,
        event: String,
        #[arg(value_parser = parse_attendance)]
        status: Attendance,
    },
}

#[derive(Args)]
struct Confirm {
    /// Confirm a destructive change.
    #[arg(long)]
    yes: bool,
}

impl Confirm {
    fn require(&self, what: &str) -> anyhow::Result<()> {
        if self.yes {
            Ok(())
        } else {
            bail!("{what} cannot be undone; repeat with --yes")
        }
    }
}

fn parse_attendance(s: &str) -> Result<Attendance, String> {
    Attendance::ALL
        .into_iter()
        .find(|a| a.as_str() == s)
        .ok_or_else(|| "expected pending, attending or declined".into())
}

fn print_link(label: &str, token: &Token, base_url: &str) {
    println!("{label}: {}", token.link(base_url));
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let url = cli
        .database_url
        .context("DATABASE_URL is not set (use --database-url or the environment)")?;
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .context("connecting to the database")?;
    run(&pool, cli.command, &cli.base_url).await
}

async fn run(pool: &PgPool, command: Command, base_url: &str) -> anyhow::Result<()> {
    let now = OffsetDateTime::now_utc();
    match command {
        Command::Ping => {
            sqlx::query("SELECT 1").execute(pool).await?;
            println!("database ok");
        }
        Command::Migrate => {
            wedding::MIGRATOR.run(pool).await?;
            println!("migrations applied");
        }
        Command::Group(cmd) => group(pool, cmd, base_url).await?,
        Command::Guest(cmd) => guest(pool, cmd).await?,
        Command::Event(EventCmd::List) => {
            for e in events::list(pool).await? {
                let deadline = e.rsvp_deadline.map_or_else(
                    || "no deadline".to_owned(),
                    |d| d.format(&Rfc3339).unwrap_or_default(),
                );
                println!("{}\t{}\t{deadline}", e.id, e.starts_on);
            }
        }
        Command::Event(EventCmd::SetDeadline { event, deadline }) => {
            let deadline = match deadline.as_str() {
                "none" => None,
                s => Some(
                    OffsetDateTime::parse(s, &Rfc3339)
                        .context("deadline must be RFC 3339 or `none`")?,
                ),
            };
            if !events::set_deadline(pool, &event, deadline).await? {
                bail!("unknown event {event:?}");
            }
            println!("deadline updated");
        }
        Command::Rsvp(RsvpCmd::Set {
            group,
            name,
            event,
            status,
        }) => {
            guests::set_attendance(pool, &group, &name, &event, status, now).await?;
            println!("{name}: {event} = {}", status.as_str());
        }
        Command::Responses {
            event,
            status,
            dietary,
        } => {
            responses(pool, event, status, dietary).await?;
        }
        Command::Summary => {
            let events = event_ids(pool).await?;
            let summary = reports::summarize(&reports::guest_lines(pool).await?, &events);
            println!("event\tattending\tdeclined\tpending\tinvited\tnot invited");
            for (event, c) in summary {
                println!(
                    "{event}\t{}\t{}\t{}\t{}\t{}",
                    c.attending,
                    c.declined,
                    c.pending,
                    c.invited(),
                    c.not_invited
                );
            }
        }
        Command::Import { file } => import(pool, &file, base_url).await?,
        Command::Export { path, dietary } => {
            let events = event_ids(pool).await?;
            let lines = reports::guest_lines(pool).await?;
            let sheets = if dietary {
                exports::dietary_sheets(&lines, &events)
            } else {
                exports::guest_sheets(&lines, &events)
            };
            exports::write(&sheets, &path)?;
            println!("wrote {} (keep it private)", path.display());
        }
    }
    Ok(())
}

async fn responses(
    pool: &PgPool,
    event: Option<String>,
    status: Option<Attendance>,
    dietary: bool,
) -> anyhow::Result<()> {
    let events = event_ids(pool).await?;
    let lines = reports::guest_lines(pool).await?;
    let matches = |g: &reports::GuestLine| {
        let event_ok = event.as_ref().is_none_or(|e| g.status(e).is_some());
        let status_ok = status.is_none_or(|s| match &event {
            Some(e) => g.status(e) == Some(s),
            None => g.attendance.values().any(|a| *a == s),
        });
        event_ok && status_ok && (!dietary || !g.dietary.is_empty())
    };
    println!(
        "group\tname\t{}\tarrival\tdeparture\tdietary\tnote",
        events.join("\t")
    );
    for g in lines.iter().filter(|g| matches(g)) {
        let statuses: Vec<_> = events
            .iter()
            .map(|e| g.status(e).map_or("-", Attendance::as_str))
            .collect();
        println!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            g.group,
            g.name,
            statuses.join("\t"),
            reports::local_time_text(g.stay.arrival),
            reports::local_time_text(g.stay.departure),
            g.dietary,
            g.note
        );
    }
    Ok(())
}

async fn import(pool: &PgPool, file: &std::path::Path, base_url: &str) -> anyhow::Result<()> {
    let file = File::open(file).with_context(|| format!("opening {}", file.display()))?;
    let groups = match guests::parse_csv(file) {
        Ok(groups) => groups,
        Err(errors) => {
            for e in &errors {
                eprintln!("line {}: {}", e.line, e.message);
            }
            bail!("{} invalid row(s); nothing imported", errors.len());
        }
    };
    let report = guests::import_csv(pool, &groups).await?;
    println!(
        "{} guest(s) added, {} already present",
        report.guests_added, report.guests_unchanged
    );
    if !report.new_groups.is_empty() {
        println!("New invitation links (shown only once):");
        for (label, token) in &report.new_groups {
            print_link(label, token, base_url);
        }
    }
    Ok(())
}

async fn event_ids(pool: &PgPool) -> anyhow::Result<Vec<String>> {
    Ok(events::list(pool)
        .await?
        .into_iter()
        .map(|e| e.id)
        .collect())
}

async fn group(pool: &PgPool, cmd: GroupCmd, base_url: &str) -> anyhow::Result<()> {
    match cmd {
        GroupCmd::List => {
            println!("label\tguests\tlink\trsvp");
            for g in guests::list_groups(pool).await? {
                let link = if g.revoked { "revoked" } else { "active" };
                let rsvp = if g.reopened { "reopened" } else { "normal" };
                println!("{}\t{}\t{link}\t{rsvp}", g.label, g.guests);
            }
        }
        GroupCmd::Create {
            label,
            guests: names,
            events,
        } => {
            let events: Vec<&str> = events.iter().map(String::as_str).collect();
            let new: Vec<_> = names.iter().map(|n| NewGuest::named(n, &events)).collect();
            let token = guests::create_group(pool, &label, &new).await?;
            print_link(&label, &token, base_url);
        }
        GroupCmd::Rotate { label } => {
            let token = guests::rotate_link(pool, &label).await?;
            print_link(&label, &token, base_url);
        }
        GroupCmd::Note { label, note } => guests::set_note(pool, &label, &note).await?,
        GroupCmd::Revoke { label } => {
            guests::revoke_link(pool, &label).await?;
            println!("{label}: link revoked");
        }
        GroupCmd::Rename { label, new_label } => {
            guests::rename_group(pool, &label, &new_label).await?;
        }
        GroupCmd::Reopen { label } => guests::set_reopened(pool, &label, true).await?,
        GroupCmd::Close { label } => guests::set_reopened(pool, &label, false).await?,
        GroupCmd::Remove { label, confirm } => {
            confirm.require("removing a group")?;
            guests::remove_group(pool, &label).await?;
        }
    }
    Ok(())
}

async fn guest(pool: &PgPool, cmd: GuestCmd) -> anyhow::Result<()> {
    match cmd {
        GuestCmd::Add {
            group,
            name,
            events,
        } => {
            let events: Vec<&str> = events.iter().map(String::as_str).collect();
            guests::add_guest(pool, &group, &NewGuest::named(&name, &events)).await?;
        }
        GuestCmd::Edit {
            group,
            name,
            rename,
            dietary,
        } => {
            let edit = GuestEdit {
                name: rename,
                dietary,
            };
            guests::edit_guest(pool, &group, &name, &edit).await?;
        }
        GuestCmd::Move { group, name, to } => guests::move_guest(pool, &group, &name, &to).await?,
        GuestCmd::Invite { group, name, event } => {
            guests::invite(pool, &group, &name, &event).await?;
        }
        GuestCmd::Uninvite {
            group,
            name,
            event,
            confirm,
        } => {
            confirm.require("uninviting removes the answer and")?;
            guests::uninvite(pool, &group, &name, &event).await?;
        }
        GuestCmd::Remove {
            group,
            name,
            confirm,
        } => {
            confirm.require("removing a guest")?;
            guests::remove_guest(pool, &group, &name).await?;
        }
    }
    Ok(())
}
