//! Catalog of the 99 agents of family 14xx (ara1400-ara1498), generated
//! from the family registry at build time of this hub. The hub itself
//! (ara1499) is not part of the 99 it catalogs.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Agent {
    pub n: u32,
    pub name: &'static str,
    pub function: &'static str,
    pub lang: &'static str,
    pub port: u32,
}

impl Agent {
    pub fn repo(&self) -> String { format!("ara{}", self.n) }
    pub fn url(&self) -> String { format!("https://github.com/allyxzs/ara{}", self.n) }
}

pub const CATALOG: &[Agent] = &[
    Agent { n: 1400, name: "Observatório · Órbitas", function: "registra e explica órbitas e passagens de satélites", lang: "Go", port: 14000 },
    Agent { n: 1401, name: "Moon Phase Planner", function: "moon phase calendar with illumination and best viewing windows", lang: "TypeScript", port: 14010 },
    Agent { n: 1402, name: "Meteor Shower Watch", function: "annual meteor showers with radiant, peak and viewing plan", lang: "Python", port: 14020 },
    Agent { n: 1403, name: "Eclipse Scout", function: "solar and lunar eclipse planner with safety checklist", lang: "Rust", port: 14030 },
    Agent { n: 1404, name: "Constellation Guide", function: "seasonal constellation finder by hemisphere and hour", lang: "Go", port: 14040 },
    Agent { n: 1405, name: "Planet Tracker", function: "naked-eye planet visibility planner with elongation notes", lang: "TypeScript", port: 14050 },
    Agent { n: 1406, name: "Telescope Logbook", function: "observing session log with seeing, targets and sketches notes", lang: "Python", port: 14060 },
    Agent { n: 1407, name: "Astrophoto Planner", function: "exposure, stacking and signal-to-noise planner for astro photos", lang: "Rust", port: 14070 },
    Agent { n: 1408, name: "Dark Sky Finder", function: "Bortle scale estimator and dark-sky trip checklist", lang: "Go", port: 14080 },
    Agent { n: 1409, name: "Star Chart Maker", function: "printable star chart data by latitude, date and hour", lang: "TypeScript", port: 14090 },
    Agent { n: 1410, name: "Station Pass Planner", function: "space station pass windows from orbital inputs, explained step by step", lang: "Python", port: 14100 },
    Agent { n: 1411, name: "Rocket Launch Diary", function: "launch log and countdown planner with viewing notes", lang: "Rust", port: 14110 },
    Agent { n: 1412, name: "Mission Timeline", function: "space missions explorer across agencies and eras", lang: "Go", port: 14120 },
    Agent { n: 1413, name: "Exoplanet Catalog", function: "filterable exoplanet catalog with discovery methods", lang: "TypeScript", port: 14130 },
    Agent { n: 1414, name: "Mars Weather Notebook", function: "sol converter, Martian seasons and weather log", lang: "Python", port: 14140 },
    Agent { n: 1415, name: "Lunar Landing Atlas", function: "crewed and robotic lunar landing sites atlas", lang: "Rust", port: 14150 },
    Agent { n: 1416, name: "Solar Wind Monitor", function: "solar wind and Kp index explainer with offline demo data", lang: "Go", port: 14160 },
    Agent { n: 1417, name: "Aurora Forecast Planner", function: "aurora probability from Kp, latitude and darkness", lang: "TypeScript", port: 14170 },
    Agent { n: 1418, name: "Comet Watch", function: "comet brightness, tail and visibility planner", lang: "Python", port: 14180 },
    Agent { n: 1419, name: "Near-Earth Asteroid Tracker", function: "close-approach table with distance in lunar distances", lang: "Rust", port: 14190 },
    Agent { n: 1420, name: "Space Debris Mapper", function: "orbital debris shells, risk and mitigation explainer", lang: "Go", port: 14200 },
    Agent { n: 1421, name: "CubeSat Designer", function: "CubeSat mass, power and link budget designer", lang: "TypeScript", port: 14210 },
    Agent { n: 1422, name: "Rocket Equation Lab", function: "delta-v and mass ratio laboratory", lang: "Python", port: 14220 },
    Agent { n: 1423, name: "Orbit Transfer Calculator", function: "Hohmann and bi-elliptic transfer calculator", lang: "Rust", port: 14230 },
    Agent { n: 1424, name: "Gravity Assist Simulator", function: "gravity slingshot simulator with honest simplifications", lang: "Go", port: 14240 },
    Agent { n: 1425, name: "Reentry Planner", function: "reentry corridor, heating and parachute descent planner", lang: "TypeScript", port: 14250 },
    Agent { n: 1426, name: "Space Station Life", function: "station crew day, supplies and exercise planner", lang: "Python", port: 14260 },
    Agent { n: 1427, name: "Astronaut Training Log", function: "astronaut-style training plan and readiness log", lang: "Rust", port: 14270 },
    Agent { n: 1428, name: "Spacesuit Systems", function: "EVA spacesuit systems and checklist simulator", lang: "Go", port: 14280 },
    Agent { n: 1429, name: "Lunar Base Planner", function: "lunar habitat modules, power and shielding budget", lang: "TypeScript", port: 14290 },
    Agent { n: 1430, name: "Mars Habitat Designer", function: "Mars habitat and ISRU resource designer", lang: "Python", port: 14300 },
    Agent { n: 1431, name: "Terraforming Sandbox", function: "long-horizon terraforming scenarios with honest limits", lang: "Rust", port: 14310 },
    Agent { n: 1432, name: "Interstellar Probe Planner", function: "interstellar travel times at fractions of light speed", lang: "Go", port: 14320 },
    Agent { n: 1433, name: "SETI Signal Lab", function: "radio signal analysis lab with synthetic candidates", lang: "TypeScript", port: 14330 },
    Agent { n: 1434, name: "Radio Telescope Notebook", function: "radio observation planner with frequency bands", lang: "Python", port: 14340 },
    Agent { n: 1435, name: "Spectrum Explorer", function: "electromagnetic spectrum and telescope types explorer", lang: "Rust", port: 14350 },
    Agent { n: 1436, name: "Black Hole Visualizer", function: "Schwarzschild radius and time dilation visualizer", lang: "Go", port: 14360 },
    Agent { n: 1437, name: "Galaxy Atlas", function: "galaxy types and famous galaxies atlas", lang: "TypeScript", port: 14370 },
    Agent { n: 1438, name: "Nebula Catalog", function: "nebulae and deep-sky objects catalog", lang: "Python", port: 14380 },
    Agent { n: 1439, name: "Star Life Cycle", function: "stellar evolution and HR diagram explorer", lang: "Rust", port: 14390 },
    Agent { n: 1440, name: "Supernova Watch", function: "supernova and transient observing log", lang: "Go", port: 14400 },
    Agent { n: 1441, name: "Cosmic Distance Ladder", function: "parallax to standard candles distance ladder calculator", lang: "TypeScript", port: 14410 },
    Agent { n: 1442, name: "Redshift Calculator", function: "redshift, recession velocity and lookback estimator", lang: "Python", port: 14420 },
    Agent { n: 1443, name: "Dark Matter Lab", function: "galaxy rotation curves and dark matter evidence lab", lang: "Rust", port: 14430 },
    Agent { n: 1444, name: "Exomoon Hunter", function: "transit timing variations exomoon lab", lang: "Go", port: 14440 },
    Agent { n: 1445, name: "Habitable Zone Calculator", function: "habitable zone calculator from stellar luminosity", lang: "TypeScript", port: 14450 },
    Agent { n: 1446, name: "Planetary Weather", function: "compare weather and atmospheres across planets", lang: "Python", port: 14460 },
    Agent { n: 1447, name: "Solar System Scale Model", function: "true-scale solar system model builder for classrooms", lang: "Rust", port: 14470 },
    Agent { n: 1448, name: "Moon Crater Atlas", function: "lunar craters and maria atlas", lang: "Go", port: 14480 },
    Agent { n: 1449, name: "Venus Explorer", function: "Venus surface, atmosphere and missions explorer", lang: "TypeScript", port: 14490 },
    Agent { n: 1450, name: "Mercury and the Sun", function: "Mercury transits, phases and solar proximity planner", lang: "Python", port: 14500 },
    Agent { n: 1451, name: "Jupiter Moons Tracker", function: "Galilean moons approximate positions tracker", lang: "Rust", port: 14510 },
    Agent { n: 1452, name: "Saturn Rings Lab", function: "Saturn ring geometry and tilt laboratory", lang: "Go", port: 14520 },
    Agent { n: 1453, name: "Ice Giants Explorer", function: "Uranus and Neptune explorer", lang: "TypeScript", port: 14530 },
    Agent { n: 1454, name: "Dwarf Planets Atlas", function: "Pluto and dwarf planets atlas", lang: "Python", port: 14540 },
    Agent { n: 1455, name: "Kuiper Belt Mapper", function: "Kuiper belt objects and resonances mapper", lang: "Rust", port: 14550 },
    Agent { n: 1456, name: "Oort Cloud Explorer", function: "Oort cloud scale and comet origins explorer", lang: "Go", port: 14560 },
    Agent { n: 1457, name: "Sunspot Diary", function: "sunspot counts and solar cycle diary", lang: "TypeScript", port: 14570 },
    Agent { n: 1458, name: "Solar Flare Watch", function: "solar flare classes and effects explainer with demo data", lang: "Python", port: 14580 },
    Agent { n: 1459, name: "Space Weather Alerts", function: "local space-weather alert rules simulator", lang: "Rust", port: 14590 },
    Agent { n: 1460, name: "Satellite Imagery Notebook", function: "Earth observation imagery notebook and band notes", lang: "Go", port: 14600 },
    Agent { n: 1461, name: "Earth from Orbit", function: "remote sensing bands and applications explorer", lang: "TypeScript", port: 14610 },
    Agent { n: 1462, name: "Climate Satellites Atlas", function: "climate and Earth-observing missions atlas", lang: "Python", port: 14620 },
    Agent { n: 1463, name: "GPS and Navigation Lab", function: "satellite trilateration laboratory", lang: "Rust", port: 14630 },
    Agent { n: 1464, name: "Mega-Constellations Lab", function: "satellite constellations planner and sky impact notes", lang: "Go", port: 14640 },
    Agent { n: 1465, name: "Space Law Notebook", function: "space treaties and rules explainer, not legal advice", lang: "TypeScript", port: 14650 },
    Agent { n: 1466, name: "Space Careers Compass", function: "space careers paths and skills compass", lang: "Python", port: 14660 },
    Agent { n: 1467, name: "Young Astronomers", function: "safe astronomy activities planner for kids and families", lang: "Rust", port: 14670 },
    Agent { n: 1468, name: "Backyard Astronomy Club", function: "astronomy club session and star-party planner", lang: "Go", port: 14680 },
    Agent { n: 1469, name: "Planetarium Show Builder", function: "planetarium show script and sequence builder", lang: "TypeScript", port: 14690 },
    Agent { n: 1470, name: "Observatory Scheduler", function: "telescope time scheduler for observatories and clubs", lang: "Python", port: 14700 },
    Agent { n: 1471, name: "Citizen Science Sky", function: "citizen-science astronomy projects tracker", lang: "Rust", port: 14710 },
    Agent { n: 1472, name: "Variable Star Observer", function: "variable star light-curve observing log", lang: "Go", port: 14720 },
    Agent { n: 1473, name: "Double Star Splitter", function: "double star separation and telescope resolution calculator", lang: "TypeScript", port: 14730 },
    Agent { n: 1474, name: "Open Cluster Atlas", function: "open star clusters atlas", lang: "Python", port: 14740 },
    Agent { n: 1475, name: "Globular Cluster Explorer", function: "globular clusters explorer", lang: "Rust", port: 14750 },
    Agent { n: 1476, name: "Milky Way Mapper", function: "Milky Way structure and our place in it mapper", lang: "Go", port: 14760 },
    Agent { n: 1477, name: "Local Group Atlas", function: "nearby galaxies of the Local Group atlas", lang: "TypeScript", port: 14770 },
    Agent { n: 1478, name: "Cosmic Microwave Background Lab", function: "CMB temperature and fluctuations laboratory", lang: "Python", port: 14780 },
    Agent { n: 1479, name: "Gravitational Waves Lab", function: "gravitational-wave chirp and merger demo lab", lang: "Rust", port: 14790 },
    Agent { n: 1480, name: "Neutrino Observatory Notebook", function: "neutrino observatories and detection notebook", lang: "Go", port: 14800 },
    Agent { n: 1481, name: "Cosmic Rays Lab", function: "cosmic rays, showers and shielding laboratory", lang: "TypeScript", port: 14810 },
    Agent { n: 1482, name: "Particles in Space Lab", function: "space radiation and particle environment laboratory", lang: "Python", port: 14820 },
    Agent { n: 1483, name: "Space Telescope Atlas", function: "space telescopes atlas from Hubble to JWST", lang: "Rust", port: 14830 },
    Agent { n: 1484, name: "Ground Observatories Atlas", function: "great ground observatories of the world atlas", lang: "Go", port: 14840 },
    Agent { n: 1485, name: "Launch Sites Atlas", function: "world launch sites atlas with latitude advantages", lang: "TypeScript", port: 14850 },
    Agent { n: 1486, name: "Space Agencies Atlas", function: "space agencies and programs atlas", lang: "Python", port: 14860 },
    Agent { n: 1487, name: "Human Spaceflight Timeline", function: "human spaceflight milestones timeline", lang: "Rust", port: 14870 },
    Agent { n: 1488, name: "Women in Space Atlas", function: "women astronauts and scientists atlas", lang: "Go", port: 14880 },
    Agent { n: 1489, name: "Brazilian Space Notebook", function: "Brazilian space program, INPE and Alcântara notebook", lang: "TypeScript", port: 14890 },
    Agent { n: 1490, name: "Astronomy Glossary", function: "trilingual astronomy glossary EN PT ES", lang: "Python", port: 14900 },
    Agent { n: 1491, name: "Sky Calendar", function: "annual sky events calendar and reminders planner", lang: "Rust", port: 14910 },
    Agent { n: 1492, name: "Light Pollution Action Plan", function: "light pollution audit and action plan for homes and cities", lang: "Go", port: 14920 },
    Agent { n: 1493, name: "Space Sustainability Planner", function: "space sustainability and debris mitigation checklist", lang: "TypeScript", port: 14930 },
    Agent { n: 1494, name: "Future Missions Board", function: "future missions board with honest status notes", lang: "Python", port: 14940 },
    Agent { n: 1495, name: "Lunar Gateway Planner", function: "lunar Gateway station modules and orbit planner", lang: "Rust", port: 14950 },
    Agent { n: 1496, name: "Mars Sample Return Planner", function: "Mars sample return chain planner with containment notes", lang: "Go", port: 14960 },
    Agent { n: 1497, name: "Ocean Worlds Explorer", function: "Europa, Enceladus and ocean worlds explorer", lang: "TypeScript", port: 14970 },
    Agent { n: 1498, name: "Search for Life Lab", function: "biosignatures and search-for-life evidence lab", lang: "Python", port: 14980 },
];

pub const LANGUAGES: [&str; 4] = ["Go", "TypeScript", "Python", "Rust"];

pub fn by_number(n: u32) -> Option<&'static Agent> {
    CATALOG.iter().find(|a| a.n == n)
}

/// Case-insensitive search over number, name and function, with an optional
/// exact language filter. Empty query matches everything.
pub fn search(query: &str, lang: Option<&str>) -> Vec<&'static Agent> {
    let q = query.trim().to_lowercase();
    CATALOG
        .iter()
        .filter(|a| lang.map_or(true, |l| a.lang.eq_ignore_ascii_case(l)))
        .filter(|a| {
            q.is_empty()
                || a.n.to_string().contains(&q)
                || a.name.to_lowercase().contains(&q)
                || a.function.to_lowercase().contains(&q)
        })
        .collect()
}

pub fn count_by_lang(lang: &str) -> usize {
    CATALOG.iter().filter(|a| a.lang == lang).count()
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn agent_json(a: &Agent) -> String {
    format!(
        "{{\"n\":{},\"name\":\"{}\",\"function\":\"{}\",\"lang\":\"{}\",\"port\":{},\"url\":\"{}\"}}",
        a.n,
        json_escape(a.name),
        json_escape(a.function),
        a.lang,
        a.port,
        a.url()
    )
}

pub fn catalog_json(agents: &[&Agent]) -> String {
    let items: Vec<String> = agents.iter().map(|a| agent_json(a)).collect();
    format!("{{\"count\":{},\"agents\":[{}]}}", agents.len(), items.join(","))
}

pub fn summary_json() -> String {
    let langs: Vec<String> = LANGUAGES
        .iter()
        .map(|l| format!("\"{}\":{}", l, count_by_lang(l)))
        .collect();
    format!(
        "{{\"family\":\"14xx\",\"hub\":1499,\"count\":{},\"range\":[1400,1498],\"by_language\":{{{}}}}}",
        CATALOG.len(),
        langs.join(",")
    )
}

pub fn demo_text() -> String {
    let mut s = String::from("ARA 1499 Central Space Hub - demo (family 14xx catalog)\n");
    s.push_str(&format!("catalog: {} agents, ara1400-ara1498 (hub ara1499 not included)\n", CATALOG.len()));
    for l in LANGUAGES {
        s.push_str(&format!("  {:<11} {}\n", l, count_by_lang(l)));
    }
    if let Some(a) = by_number(1400) {
        s.push_str(&format!("first: ara{} {} - {} ({}, port {})\n", a.n, a.name, a.function, a.lang, a.port));
    }
    if let Some(a) = by_number(1498) {
        s.push_str(&format!("last:  ara{} {} - {} ({}, port {})\n", a.n, a.name, a.function, a.lang, a.port));
    }
    let moon = search("moon", None);
    s.push_str(&format!("search \"moon\": {} agents\n", moon.len()));
    s
}

/// Deterministic SVG chart: agents per language in the catalog.
pub fn grafico_svg() -> String {
    let colors = ["#7dd3fc", "#a78bfa", "#4ade80", "#fb923c"];
    let (w, row_h, top, left, max_w) = (880, 52, 70, 150, 620);
    let h = top + LANGUAGES.len() * row_h + 40;
    let mut body = String::new();
    for (i, l) in LANGUAGES.iter().enumerate() {
        let y = top + i * row_h;
        let count = count_by_lang(l);
        let seg = count as f64 / 25.0 * max_w as f64;
        body.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" text-anchor=\"end\" fill=\"#e0f2fe\" font-size=\"17\" font-family=\"sans-serif\">{}</text>",
            left - 14, y + 24, l));
        body.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{:.1}\" height=\"32\" rx=\"8\" fill=\"{}\"/>",
            left, y, seg, colors[i]));
        body.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" fill=\"#f0f9ff\" font-size=\"17\" font-weight=\"bold\" font-family=\"sans-serif\">{}</text>",
            left as f64 + seg + 12.0, y + 23, count));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" role=\"img\" aria-label=\"Agents per language chart\">\
         <rect width=\"{}\" height=\"{}\" fill=\"#04121f\"/>\
         <text x=\"{}\" y=\"42\" fill=\"#f0f9ff\" font-size=\"22\" font-weight=\"bold\" font-family=\"sans-serif\">Family 14xx - 99 agents by language</text>{}</svg>\n",
        w, h, w, h, left, body)
}
