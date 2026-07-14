use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};

const STATIONS: &[&str] = &[
    "Abha", "Abidjan", "Abéché", "Accra", "Addis Ababa", "Adelaide", "Aden", "Ahvaz",
    "Albuquerque", "Alexandra", "Algiers", "Alice Springs", "Amsterdam", "Anadyr", "Anchorage",
    "Andorra la Vella", "Ankara", "Antananarivo", "Antsiranana", "Arkhangelsk", "Ashgabat",
    "Asmara", "Assab", "Athens", "Atlanta", "Auckland", "Austin", "Baghdad", "Baguio",
    "Baku", "Baltimore", "Bamako", "Bangkok", "Bangui", "Banjul", "Barcelona", "Bata",
    "Batumi", "Beijing", "Beirut", "Belgrade", "Belize City", "Benghazi", "Bergen", "Berlin",
    "Bilbao", "Birao", "Bishkek", "Bissau", "Blantyre", "Bloemfontein", "Boise", "Bordeaux",
    "Bosaso", "Boston", "Bouaké", "Bratislava", "Brazzaville", "Bridgetown", "Brisbane",
    "Bucharest", "Budapest", "Bujumbura", "Cabo San Lucas", "Cairns", "Cairo", "Calgary",
    "Canberra", "Cape Town", "Caracas", "Cardiff", "Casablanca", "Changsha", "Charlotte",
    "Chiang Mai", "Chicago", "Chihuahua", "Chișinău", "Chongqing", "Christchurch", "City of San Marino",
    "Colombo", "Columbus", "Conakry", "Copenhagen", "Cotonou", "Cracow", "Dakar", "Dallas",
    "Damascus", "Dampier", "Dar es Salaam", "Darwin", "Denpasar", "Denver", "Detroit",
    "Dhaka", "Dikson", "Dodoma", "Dolisie", "Douala", "Dubai", "Dublin", "Dunedin",
    "Durban", "Dushanbe", "Edinburgh", "Edmonton", "El Paso", "Entebbe", "Erzurum", "Fairbanks",
    "Fianarantsoa", "Flores", "Frankfurt", "Fresno", "Fukuoka", "Gaborone", "Gagnoa",
    "Gangtok", "Garissa", "Geneva", "Georgetown", "Ghanzi", "Gjoa Haven", "Guadalajara",
    "Guangzhou", "Guatemala City", "Halifax", "Hamburg", "Hamilton", "Hanga Roa", "Hanoi",
    "Harare", "Harbin", "Hargeisa", "Hat Yai", "Havana", "Helsinki", "Heraklion", "Hiroshima",
    "Ho Chi Minh City", "Hobart", "Hong Kong", "Honiara", "Honolulu", "Houston", "Ifrane",
    "Indianapolis", "Iqaluit", "Irkutsk", "Istanbul", "İzmir", "Jacksonville", "Jakarta",
    "Jayapura", "Jerusalem", "Johannesburg", "Jos", "Juba", "Kabul", "Kampala", "Kandi",
    "Kankan", "Kano", "Kansas City", "Karachi", "Karonga", "Kathmandu", "Khartoum", "Kingston",
    "Kinshasa", "Kolkata", "Kuala Lumpur", "Kumasi", "Kunming", "Kuopio", "Kuwait City",
    "Kyiv", "Kyoto", "La Ceiba", "La Paz", "Lagos", "Lahore", "Lake Havasu City", "Lake Tekapo",
    "Las Palmas de Gran Canaria", "Las Vegas", "Launceston", "Lhasa", "Libreville", "Lisbon",
    "Livingstone", "Ljubljana", "Lodwar", "Lomé", "London", "Los Angeles", "Louisville",
    "Luanda", "Lubumbashi", "Lusaka", "Luxembourg City", "Macau", "Madrid", "Mahajanga",
    "Makassar", "Manado", "Managua", "Manama", "Manaus", "Manila", "Maputo", "Marrakesh",
    "Marseille", "Maun", "Medan", "Mek'ele", "Melbourne", "Memphis", "Mexicali", "Mexico City",
    "Miami", "Milan", "Milwaukee", "Minneapolis", "Minsk", "Mogadishu", "Monaco", "Moncton",
    "Monterrey", "Montevideo", "Montreal", "Moscow", "Mumbai", "Murmansk", "Muscat", "Mzuzu",
    "N'Djamena", "Naha", "Nairobi", "Nakhon Ratchasima", "Napier", "Napoli", "Nashville",
    "Nassau", "Ndola", "New Delhi", "New Orleans", "New York City", "Ngaoundéré", "Niamey",
    "Nicosia", "Niigata", "Nouadhibou", "Nouakchott", "Novosibirsk", "Nuuk", "Odesa", "Odienné",
    "Oklahoma City", "Omaha", "Osaka", "Oslo", "Ottawa", "Ouagadougou", "Ouahigouya",
    "Ouarzazate", "Oxford", "Palembang", "Palermo", "Palm Springs", "Palmerston North",
    "Panama City", "Parakou", "Paris", "Perth", "Petropavlovsk-Kamchatsky", "Philadelphia",
    "Phnom Penh", "Phoenix", "Pittsburgh", "Podgorica", "Pointe-Noire", "Pontianak", "Port Moresby",
    "Port Sudan", "Port Vila", "Port-Gentil", "Portland (OR)", "Porto", "Prague", "Praia",
    "Pretoria", "Pyongyang", "Rabat", "Rangpur", "Reggane", "Reykjavík", "Riga", "Riyadh",
    "Rome", "Roseau", "Rostov-on-Don", "Sacramento", "Saint Petersburg", "Saint-Pierre",
    "Salt Lake City", "San Antonio", "San Diego", "San Francisco", "San Jose", "San José",
    "San Salvador", "Sana'a", "Santo Domingo", "Sapporo", "Sarajevo", "Saskatoon", "Seattle",
    "Seoul", "Seville", "Shanghai", "Singapore", "Skopje", "Sochi", "Sofia", "Sokoto",
    "Split", "St. John's", "St. Louis", "Stockholm", "Surabaya", "Suva", "Suwałki",
    "Sydney", "Ségou", "Tabora", "Tabriz", "Taipei", "Tallinn", "Tamale", "Tamanrasset",
    "Tampa", "Tashkent", "Tauranga", "Tbilisi", "Tegucigalpa", "Tehran", "Tel Aviv", "Thessaloniki",
    "Thiès", "Tijuana", "Timbuktu", "Tirana", "Toamasina", "Tokyo", "Toliara", "Toluca",
    "Toronto", "Tripoli", "Tromsø", "Tucson", "Tunis", "Ulaanbaatar", "Upington", "Vaduz",
    "Valencia", "Valletta", "Vancouver", "Veracruz", "Vienna", "Vientiane", "Villahermosa",
    "Vilnius", "Virginia Beach", "Vladivostok", "Warsaw", "Washington, D.C.", "Wau",
    "Wellington", "Whitehorse", "Wichita", "Winnipeg", "Wrocław", "Xi'an", "Yakutsk",
    "Yangon", "Yaoundé", "Yellowknife", "Yerevan", "Yinchuan", "Zagreb", "Zanzibar City",
    "Zürich",
];

// splitmix64
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

fn push_u64(buf: &mut Vec<u8>, mut n: u64) {
    let start = buf.len();
    if n == 0 {
        buf.push(b'0');
        return;
    }
    while n > 0 {
        buf.push(b'0' + (n % 10) as u8);
        n /= 10;
    }
    buf[start..].reverse();
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let rows: u64 = args
        .get(1)
        .expect("usage: gen <row_count> <output_path> [seed]")
        .parse()
        .expect("row_count must be a number");
    let out_path = args.get(2).expect("usage: gen <row_count> <output_path> [seed]");
    let seed: u64 = args.get(3).map(|s| s.parse().unwrap()).unwrap_or(rows ^ 0x1234_5678_9abc_def0);

    let file = File::create(out_path).expect("failed to create output file");
    let mut w = BufWriter::with_capacity(8 << 20, file);
    let mut rng = Rng(seed);
    let mut buf = Vec::with_capacity(64);

    for _ in 0..rows {
        let station = STATIONS[rng.below(STATIONS.len() as u64) as usize];
        let negative = rng.below(5) == 0; // ~20% negative, like real-world temps
        let whole = rng.below(100);
        let frac = rng.below(10);

        buf.clear();
        buf.extend_from_slice(station.as_bytes());
        buf.push(b';');
        if negative {
            buf.push(b'-');
        }
        push_u64(&mut buf, whole);
        buf.push(b'.');
        buf.push(b'0' + frac as u8);
        buf.push(b'\n');

        w.write_all(&buf).unwrap();
    }

    w.flush().unwrap();
}
