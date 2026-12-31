use pixelwalker::{
    Client,
    api::{User, World},
};
use std::{format, println};

fn main() -> anyhow::Result<()> {
    let _ = dotenvy::dotenv();
    let client = Client::new().auth_with_email_password()?;
    let auth_id = client.auth_id();
    let bot = client.collection::<User>().view(&auth_id)?;

    println!("<!-- Logged in as {}. -->", bot.username);
    println!();

    // General stats
    println!("# General Stats");
    println!();
    println!("- Total Worlds: {}", client.collection::<World>().len()?);
    println!("- Total Users: {}", client.collection::<User>().len()?);
    println!();

    // Most wooted worlds
    println!("# Most Wooted Worlds");
    println!();
    println!("| {0:>7} | Woots | Title{0:>25} | Owner{0:>15} |", "");
    println!("|:{0:->7}:|:{0:->5}:|:{0:->30}-|:{0:->20}-|", "");
    for (idx, world) in client
        .collection::<World>()
        .sort("-woots")
        .sort("-plays")
        .take(20)?
        .iter()
        .enumerate()
    {
        let owner = client.collection::<User>().view(&world.owner)?;
        println!(
            "| {:>7} | {:>5} | {:<30} | {:>20} |",
            format!("**{}.**", idx + 1),
            world.woots,
            world.title,
            owner.username
        );
    }
    println!();

    // Most played worlds
    println!("# Most Played Worlds");
    println!();
    println!("| {0:>7} | Plays | Title{0:>25} | Owner{0:>15} |", "");
    println!("|:{0:->7}:|:{0:->5}:|:{0:->30}-|:{0:->20}-|", "");
    for (idx, world) in client
        .collection::<World>()
        .sort("-plays")
        .take(20)?
        .iter()
        .enumerate()
    {
        let owner = client.collection::<User>().view(&world.owner)?;
        println!(
            "| {:>7} | {:>5} | {:<30} | {:>20} |",
            format!("**{}.**", idx + 1),
            world.plays,
            world.title,
            owner.username
        );
    }
    println!();

    // Self worlds
    println!("# Bot Worlds");
    println!();
    println!("These are all the worlds the bot account has access to.");
    println!();
    println!("| Id{0:>13} | Title{0:>25} | Visibility |", "");
    println!("|:{0:->15}:|:{0:->30}-|:{0:->10}:|", "");
    for world in client
        .collection::<World>()
        .filter(format!("owner = {:?}", auth_id))
        .collect()?
        .iter()
    {
        println!(
            "| {:<15} | {:<30} | {:<10} |",
            world.id, world.title, world.visibility
        );
    }
    println!();

    // Players with most trophies in library
    println!("# Top Library Players");
    println!();
    println!("These are the players with most trophies in the library.");
    println!();
    println!("| {0:>7} | Name{0:>16} | Trohies | Stars    |", "");
    println!("|:{0:->7}:|:{0:->20}:|:{0:->8}-|:{0:->8}:|", "");
    for (idx, user) in client
        .collection::<User>()
        .sort("-libraryTrophies,-libraryStars")
        .take(20)?
        .iter()
        .enumerate()
    {
        println!(
            "| {:>7} | {:<20} | {:<8} | {:<8} |",
            format!("**{}.**", idx + 1),
            user.username,
            user.library_trophies,
            user.library_stars,
        );
    }
    println!();

    // Players with most creator points in library
    println!("# Top Creators");
    println!();
    println!("These are the players with most creator points in the library.");
    println!();
    println!("| {0:>7} | Name{0:>16} | Creator Points |", "");
    println!("|:{0:->7}:|:{0:->20}:|:{0:->14}-|", "");
    for (idx, user) in client
        .collection::<User>()
        .sort("-libraryCreatorPoints")
        .take(20)?
        .iter()
        .enumerate()
    {
        println!(
            "| {:>7} | {:<20} | {:<14} |",
            format!("**{}.**", idx + 1),
            user.username,
            user.library_creator_points
        );
    }
    println!();

    // Players with most bonus energy
    println!("# Top Savers");
    println!();
    println!("These are the players with most bonus energy saved.");
    println!();
    println!("| {0:>7} | Name{0:>16} | Bonus Energy |", "");
    println!("|:{0:->7}:|:{0:->20}:|:{0:->12}-|", "");
    for (idx, user) in client
        .collection::<User>()
        .sort("-bonusEnergy")
        .take(20)?
        .iter()
        .enumerate()
    {
        println!(
            "| {:>7} | {:<20} | {:<12} |",
            format!("**{}.**", idx + 1),
            user.username,
            user.bonus_energy
        );
    }
    println!();

    Ok(())
}
