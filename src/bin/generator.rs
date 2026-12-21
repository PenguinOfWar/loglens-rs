use jiff::{Unit, ZonedDateTime};
use rand::RngExt;
use std::env;
use std::fmt;
use std::io::{BufWriter, Write, stdout};
use std::net::Ipv4Addr;
use std::time::Instant;

const HTTP_CODES: [u16; 15] = [
    200, 201, 202, 204, 301, 302, 304, 400, 401, 403, 404, 500, 502, 503, 504,
];
const HTTP_METHODS: [&str; 4] = ["GET", "POST", "PUT", "DELETE"];

const ACTORS: [&str; 3] = ["valid.user", "bad.user", "administrator"];

const USER_AGENTS: [&str; 2] = [
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/93.0.4577.63 Safari/537.36",
    "curl/7.73.0",
];

const PROTOCOLS: [&str; 2] = ["HTTP/1.1", "HTTP/2"];

const REFERRERS: [&str; 10] = [
    "https://example.com/",
    "https://example.com/about",
    "https://example.com/contact",
    "https://example.com/products",
    "https://example.com/services",
    "https://example.com/blog",
    "https://example.com/faq",
    "https://example.com/terms",
    "https://example.com/privacy",
    "https://example.com/help",
];

#[derive(Debug)]
pub enum Errors {
    InvalidCount,
}

impl fmt::Display for Errors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Errors::InvalidCount => write!(f, "invalid count"),
        }
    }
}

impl std::error::Error for Errors {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    let mut writer = BufWriter::new(stdout());

    let args: Vec<String> = env::args().collect();

    let count_arg = args.get(1);

    if count_arg == None || count_arg.unwrap().parse::<i32>().is_err() {
        return Err(Box::new(Errors::InvalidCount));
    }

    let mut count: i32 = if let Some(count) = count_arg {
        count.parse::<i32>()?
    } else {
        1
    };

    if count < 1 {
        count = 1;
    }

    let mut rng = rand::rng();

    let now = ZonedDateTime::now().round(Unit::Second)?;

    // match the command log format for dates
    // e.g. 17/Sep/2021:13:51:27 -0400
    let clf_date = now.strftime("%d/%b/%Y:%H:%M:%S %z");

    for _i in 0..count {
        let addr = Ipv4Addr::new(
            rng.random_range(1..=255),
            rng.random_range(0..=255),
            rng.random_range(0..=255),
            rng.random_range(1..=255),
        );

        let slug = rng.random_range(1..=5000);
        let path = format!("/page/{}", slug);
        let code = HTTP_CODES[rng.random_range(0..HTTP_CODES.len())];

        // randomly select an actor with a bias towards valid.user
        let dice_roll = rng.random_range(0..6);
        let actor = if dice_roll <= 4 {
            ACTORS[0]
        } else {
            ACTORS[rng.random_range(0..ACTORS.len())]
        };

        // randomly select a method with a bias towards GET
        let method = if dice_roll >= 2 {
            HTTP_METHODS[0]
        } else {
            HTTP_METHODS[rng.random_range(0..HTTP_METHODS.len())]
        };

        let size_bytes = rng.random_range(0..10000);

        let user_agent = if dice_roll <= 4 {
            USER_AGENTS[0]
        } else {
            USER_AGENTS[rng.random_range(0..USER_AGENTS.len())]
        };

        let protocol = PROTOCOLS[rng.random_range(0..PROTOCOLS.len())];

        let referrer = REFERRERS[rng.random_range(0..REFERRERS.len())];

        let time_ms: f64 = rng.random_range(0.1..1.5);

        writeln!(
            writer,
            "{} - {} [{}] \"{} {} {}\" {} {} \"{}\" \"{}\" {:.3}",
            addr,
            actor,
            clf_date,
            method,
            path,
            protocol,
            code,
            size_bytes,
            referrer,
            user_agent,
            time_ms
        )?;
    }

    dbg!(start.elapsed().as_millis());

    Ok(())
}
