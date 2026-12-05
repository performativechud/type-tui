//! Locally bundled English prose passages for the typing test.
//! Extend this collection by appending to `PASSAGES` below.
//! Also provides filtering utilities and random word generation.

use rand::Rng;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const PASSAGES: &[&str] = &[
    "The old lighthouse stood at the edge of the cliff, its weathered stones bearing witness to countless storms that had battered the coastline over the centuries. Sailors still relied on its beam to guide them safely through the treacherous waters that surrounded the small harbor town nestled below.",
    "Morning light filtered through the canopy of ancient oak trees, casting dappled shadows across the mossy forest floor. A gentle breeze carried the sweet scent of wildflowers drifting up from the meadow beyond, while somewhere in the distance a solitary robin began its cheerful song to greet the new day.",
    "The library was a temple of knowledge, filled with towering shelves of leather-bound books that held within their pages the accumulated wisdom of generations. Dust motes danced in the golden sunlight streaming through tall arched windows as the old librarian quietly cataloged a recent donation of rare manuscripts.",
    "Coffee steam curled upward from the cracked ceramic mug as she sat by the window watching rain streak down the glass in thin silver rivulets. The cafe was nearly empty except for a few regulars hunched over laptops and newspapers, finding comfort in the familiar ambient noise of clinking cups and low murmured conversation.",
    "The mountain trail wound its way upward through dense pine forests and across rocky outcrops that offered breathtaking views of the valley far below. Every switchback revealed a new panorama of rolling hills and crystal clear streams cutting through emerald green meadows dotted with colorful wildflowers swaying gently in the high altitude wind.",
    "In the heart of the bustling city a hidden garden offered an unexpected sanctuary from the constant roar of traffic and the hurried footsteps of commuters rushing between meetings. Stone benches surrounded flower beds bursting with roses in shades of crimson and gold, while a small fountain provided a soothing counterpoint to the urban cacophony just beyond the iron gate.",
    "The musician tuned her violin carefully before stepping onto the stage, feeling the weight of anticipation settle over the darkened auditorium. When she drew the bow across the strings the first pure note rang out with such clarity and precision that even the most skeptical critics in the front row leaned forward with rapt attention.",
    "Autumn leaves carpeted the winding path through the park in layers of burnt orange and deep amber, crunching satisfyingly underfoot with every step. The crisp air carried the distant sound of children laughing as they built elaborate forts from fallen branches near the frozen pond where ducks gathered in tight formation seeking warmth against the coming winter.",
    "The ancient astronomical observatory sat high atop the snow-capped peak, far above the light pollution of the city below. Through its massive dome telescope astronomers observed distant galaxies and nebulae, unlocking cosmic mysteries that had puzzled humanity since the dawn of skywatching.",
    "A cozy hearth fire crackled softly in the corner of the rustic cabin as snow began to fall outside in giant lazy flakes. Inside, the warm aroma of baking cinnamon rolls filled the air, blending with the scent of freshly chopped cedar logs resting near the stone fireplace.",
    "The sun dipped below the horizon in a magnificent display of vibrant violet and molten gold, painting the quiet harbor in vivid warm tones. Fishing boats swayed rhythmically at anchor while sea gulls swooped overhead, calling out to one another in the fading twilight.",
    "Deep in the ancient rainforest, giant ferns and towering mahogany trees created a lush green cathedral teeming with exotic wildlife. Colorful parrots darted through the thick canopy while miniature tree frogs sang a rhythmic chorus that echoed across the damp jungle floor.",
    "The craftsman worked with patient precision, carefully carving intricate floral patterns into the dark walnut cabinet. Decades of experience guided his chisel with effortless confidence, turning a simple block of hardwood into a masterpiece of functional art.",
    "Early morning fog hovered low over the calm surface of the mirror-like lake, obscuring the far shore in a soft white veil. A single wooden canoe cut silently through the still water, leaving gentle ripples that expanded outward toward the reedy banks.",
    "The narrow cobblestone street twisted through the historic quarter of the old European city, lined with centuries-old timbered houses. Flower boxes overflowing with red geraniums brightened every windowsill, creating a postcard picture of timeless charm and tranquility.",
    "The first snowfall of the season blanketed the quiet suburban neighborhood in a thick, untouched quilt of white. Children darted outside in bright puffy jackets, their small boots carving winding trails through the pristine powder as they chased each other toward the end of the street where the biggest snowman of the winter was already taking shape.",
    "The old railroad bridge stretched across the wide river, its rusted steel girders holding the weight of a century of crossings. Long ago, steam engines thundered over it at full speed, their whistles echoing off the far banks, but now only the occasional freight train rumbles across, slow and heavy, barely disturbing the still water far below.",
    "In the small coastal village, fishermen mended their nets on the wharf each evening as the sun melted into the horizon. The smell of salt and tar hung in the air, and the creak of mooring ropes against the wooden pilings provided a steady rhythm to the quiet harbor, where silver hulls rocked gently in the fading light.",
    "The children gathered around the old storyteller beneath the wide branches of the century elm, their faces turned upward with rapt attention. His voice carried the weight of years, weaving tales of brave adventurers and forgotten kingdoms that made the twilight hours feel longer and the coming dark less frightening.",
    "The desert wind swept across the open plain, lifting columns of golden dust that glowed amber in the late afternoon light. Far in the distance, the silhouettes of ancient sandstone buttes stood sentinel against the sky, unchanged for millennia, keeping silent watch over the vast and empty landscape below.",
    "The grandmother's kitchen was a place where time moved slowly, measured in the rise of bread and the simmer of soup. Wooden chairs scraped softly against the tile floor, and the clock on the wall ticked a patient, unhurried rhythm that seemed to match the easy pace of the afternoons spent there.",
];

static PICK_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Common English words for random word generation.
const COMMON_WORDS: &[&str] = &[
    "the",
    "be",
    "to",
    "of",
    "and",
    "a",
    "in",
    "that",
    "have",
    "i",
    "it",
    "for",
    "not",
    "on",
    "with",
    "he",
    "as",
    "you",
    "do",
    "at",
    "this",
    "but",
    "his",
    "by",
    "from",
    "they",
    "we",
    "say",
    "her",
    "she",
    "or",
    "an",
    "will",
    "my",
    "one",
    "all",
    "would",
    "there",
    "their",
    "what",
    "so",
    "up",
    "out",
    "if",
    "about",
    "who",
    "get",
    "which",
    "go",
    "me",
    "when",
    "make",
    "can",
    "like",
    "time",
    "no",
    "just",
    "him",
    "know",
    "take",
    "people",
    "into",
    "year",
    "your",
    "good",
    "some",
    "could",
    "them",
    "see",
    "other",
    "than",
    "then",
    "now",
    "look",
    "only",
    "come",
    "its",
    "over",
    "think",
    "also",
    "back",
    "after",
    "use",
    "two",
    "how",
    "our",
    "work",
    "first",
    "well",
    "way",
    "even",
    "new",
    "want",
    "because",
    "any",
    "these",
    "give",
    "day",
    "most",
    "us",
    "is",
    "water",
    "long",
    "find",
    "here",
    "thing",
    "life",
    "still",
    "always",
    "those",
    "both",
    "many",
    "once",
    "run",
    "left",
    "much",
    "great",
    "right",
    "part",
    "place",
    "must",
    "large",
    "own",
    "under",
    "read",
    "why",
    "found",
    "since",
    "study",
    "each",
    "book",
    "eye",
    "never",
    "last",
    "let",
    "thought",
    "city",
    "tree",
    "cross",
    "farm",
    "hard",
    "start",
    "might",
    "story",
    "saw",
    "far",
    "sea",
    "draw",
    "left",
    "late",
    "run",
    "don't",
    "while",
    "press",
    "close",
    "night",
    "real",
    "life",
    "few",
    "north",
    "open",
    "seem",
    "together",
    "next",
    "white",
    "children",
    "begin",
    "got",
    "walk",
    "example",
    "ease",
    "paper",
    "group",
    "always",
    "music",
    "those",
    "both",
    "mark",
    "often",
    "letter",
    "until",
    "mile",
    "river",
    "car",
    "feet",
    "care",
    "second",
    "book",
    "carry",
    "took",
    "science",
    "eat",
    "room",
    "friend",
    "began",
    "idea",
    "fish",
    "mountain",
    "stop",
    "once",
    "base",
    "hear",
    "horse",
    "cut",
    "sure",
    "watch",
    "color",
    "face",
    "wood",
    "main",
    "enough",
    "plain",
    "girl",
    "usual",
    "young",
    "ready",
    "above",
    "ever",
    "red",
    "list",
    "though",
    "feel",
    "talk",
    "bird",
    "soon",
    "body",
    "dog",
    "family",
    "direct",
    "pose",
    "leave",
    "song",
    "measure",
    "door",
    "product",
    "black",
    "short",
    "numeral",
    "class",
    "wind",
    "question",
    "happen",
    "complete",
    "ship",
    "area",
    "half",
    "rock",
    "order",
    "fire",
    "south",
    "problem",
    "piece",
    "told",
    "knew",
    "pass",
    "farm",
    "top",
    "whole",
    "king",
    "size",
    "heard",
    "best",
    "hour",
    "better",
    "true",
    "during",
    "hundred",
    "five",
    "remember",
    "step",
    "early",
    "hold",
    "west",
    "ground",
    "interest",
    "reach",
    "fast",
    "verb",
    "sing",
    "listen",
    "six",
    "table",
    "travel",
    "less",
    "morning",
    "ten",
    "simple",
    "several",
    "vowel",
    "toward",
    "war",
    "lay",
    "against",
    "pattern",
    "slow",
    "center",
    "love",
    "person",
    "money",
    "serve",
    "appear",
    "road",
    "map",
    "rain",
    "rule",
    "govern",
    "pull",
    "cold",
    "notice",
    "voice",
    "unit",
    "power",
    "town",
    "fine",
    "certain",
    "fly",
    "fall",
    "lead",
    "cry",
    "dark",
    "machine",
    "note",
    "wait",
    "plan",
    "figure",
    "star",
    "box",
    "noun",
    "field",
    "rest",
    "correct",
    "able",
    "pound",
    "done",
    "beauty",
    "drive",
    "stood",
    "contain",
    "front",
    "teach",
    "week",
    "final",
    "gave",
    "green",
    "oh",
    "quick",
    "develop",
    "ocean",
    "warm",
    "free",
    "minute",
    "strong",
    "special",
    "mind",
    "behind",
    "clear",
    "tail",
    "produce",
    "fact",
    "street",
    "inch",
    "multiply",
    "nothing",
    "course",
    "stay",
    "wheel",
    "full",
    "force",
    "blue",
    "object",
    "decide",
    "surface",
    "deep",
    "moon",
    "island",
    "foot",
    "system",
    "busy",
    "test",
    "record",
    "boat",
    "common",
    "gold",
    "possible",
    "plane",
    "stead",
    "dry",
    "wonder",
    "laugh",
    "thousand",
    "ago",
    "ran",
    "check",
    "game",
    "shape",
    "equate",
    "hot",
    "miss",
    "brought",
    "heat",
    "snow",
    "tire",
    "bring",
    "yes",
    "distant",
    "fill",
    "east",
    "paint",
    "language",
    "among",
    "grand",
    "ball",
    "yet",
    "wave",
    "drop",
    "heart",
    "am",
    "present",
    "heavy",
    "dance",
    "engine",
    "position",
    "arm",
    "wide",
    "sail",
    "material",
    "fraction",
    "forest",
    "sit",
    "race",
    "window",
    "store",
    "summer",
    "train",
    "sleep",
    "prove",
    "lone",
    "leg",
    "exercise",
    "wall",
    "catch",
    "mount",
    "wish",
    "sky",
    "board",
    "joy",
    "winter",
    "sat",
    "written",
    "wild",
    "instrument",
    "kept",
    "glass",
    "grass",
    "cow",
    "job",
    "edge",
    "sign",
    "visit",
    "past",
    "soft",
    "fun",
    "bright",
    "gas",
    "weather",
    "month",
    "million",
    "bear",
    "finish",
    "happy",
    "hope",
    "flower",
    "clothe",
    "strange",
    "gone",
    "jump",
    "baby",
    "eight",
    "village",
    "meet",
    "root",
    "buy",
    "raise",
    "solve",
    "metal",
    "whether",
    "push",
    "seven",
    "paragraph",
    "third",
    "shall",
    "held",
    "hair",
    "describe",
    "cook",
    "floor",
    "either",
    "result",
    "burn",
    "hill",
    "safe",
    "cat",
    "century",
    "consider",
    "type",
    "law",
    "bit",
    "coast",
    "copy",
    "phrase",
    "silent",
    "tall",
    "sand",
    "soil",
    "roll",
    "temperature",
    "finger",
    "industry",
    "value",
    "fight",
    "lie",
    "beat",
    "excite",
    "natural",
    "view",
    "sense",
    "ear",
    "else",
    "quite",
    "broke",
    "case",
    "middle",
    "kill",
    "son",
    "lake",
    "moment",
    "scale",
    "loud",
    "spring",
    "observe",
    "child",
    "straight",
    "consonant",
    "nation",
    "dictionary",
    "milk",
    "speed",
    "method",
    "organ",
    "pay",
    "age",
    "section",
    "dress",
    "cloud",
    "surprise",
    "quiet",
    "stone",
    "tiny",
    "climb",
    "cool",
    "design",
    "poor",
    "lot",
    "experiment",
    "bottom",
    "key",
    "iron",
    "single",
    "stick",
    "flat",
    "twenty",
    "skin",
    "smile",
    "crease",
    "hole",
    "trade",
    "melody",
    "trip",
    "office",
    "receive",
    "row",
    "mouth",
    "exact",
    "symbol",
    "die",
    "least",
    "trouble",
    "shout",
    "except",
    "wrote",
    "seed",
    "tone",
    "join",
    "suggest",
    "clean",
    "break",
    "lady",
    "yard",
    "rise",
    "bad",
    "blow",
    "oil",
    "blood",
    "touch",
    "grew",
    "cent",
    "mix",
    "team",
    "wire",
    "cost",
    "lost",
    "brown",
    "wear",
    "garden",
    "equal",
    "sent",
    "choose",
    "fell",
    "fit",
    "flow",
    "fair",
    "bank",
    "collect",
    "save",
    "control",
    "decimal",
    "gentle",
    "woman",
    "captain",
    "practice",
    "separate",
    "difficult",
    "doctor",
    "please",
    "protect",
    "noon",
    "whose",
    "locate",
    "ring",
    "character",
    "insect",
    "caught",
    "period",
    "indicate",
    "radio",
    "spoke",
    "atom",
    "human",
    "history",
    "effect",
    "electric",
    "expect",
    "crop",
    "modern",
    "element",
    "hit",
    "student",
    "corner",
    "party",
    "supply",
    "bone",
    "rail",
    "imagine",
    "provide",
    "agree",
    "thus",
    "capital",
    "won't",
    "chair",
    "danger",
    "fruit",
    "rich",
    "thick",
    "soldier",
    "process",
    "operate",
    "guess",
    "necessary",
    "sharp",
    "wing",
    "create",
    "neighbor",
    "wash",
    "bat",
    "rather",
    "crowd",
    "corn",
    "compare",
    "poem",
    "string",
    "bell",
    "depend",
    "meat",
    "rub",
    "tube",
    "famous",
    "dollar",
    "stream",
    "fear",
    "sight",
    "thin",
    "triangle",
    "planet",
    "hurry",
    "chief",
    "colony",
    "clock",
    "mine",
    "tie",
    "enter",
    "major",
    "fresh",
    "search",
    "send",
    "yellow",
    "gun",
    "allow",
    "print",
    "dead",
    "spot",
    "desert",
    "suit",
    "current",
    "lift",
    "rose",
    "arrive",
    "master",
    "track",
    "parent",
    "shore",
    "division",
    "sheet",
    "substance",
    "favor",
    "connect",
    "post",
    "spend",
    "chord",
    "fat",
    "glad",
    "original",
    "share",
    "station",
    "dad",
    "bread",
    "charge",
    "proper",
    "bar",
    "offer",
    "segment",
    "slave",
    "duck",
    "instant",
    "market",
    "degree",
    "populate",
    "chick",
    "dear",
    "enemy",
    "reply",
    "drink",
    "occur",
    "support",
    "speech",
    "nature",
    "range",
    "steam",
    "motion",
    "path",
    "liquid",
    "log",
    "meant",
    "quotient",
    "teeth",
    "shell",
    "neck",
    "oxygen",
    "sugar",
    "death",
    "pretty",
    "skill",
    "women",
    "season",
    "solution",
    "magnet",
    "silver",
    "thank",
    "branch",
    "match",
    "suffix",
    "especially",
    "fig",
    "afraid",
    "huge",
    "sister",
    "steel",
    "discuss",
    "forward",
    "similar",
    "guide",
    "experience",
    "score",
    "apple",
    "bought",
    "led",
    "pitch",
    "coat",
    "mass",
    "card",
    "band",
    "rope",
    "slip",
    "win",
    "dream",
    "evening",
    "condition",
    "feed",
    "tool",
    "total",
    "basic",
    "smell",
    "valley",
    "nor",
    "double",
    "seat",
    "continue",
    "block",
    "chart",
    "hat",
    "sell",
    "success",
    "company",
    "subtract",
    "event",
    "particular",
    "deal",
    "swim",
    "term",
    "opposite",
    "wife",
    "shoe",
    "shoulder",
    "spread",
    "arrange",
    "camp",
    "invent",
    "cotton",
    "born",
    "determine",
    "quart",
    "nine",
    "truck",
    "noise",
    "level",
    "chance",
    "gather",
    "shop",
    "stretch",
    "throw",
    "shine",
    "property",
    "column",
    "molecule",
    "select",
    "wrong",
    "gray",
    "repeat",
    "require",
    "broad",
    "prepare",
    "salt",
    "nose",
    "plural",
    "anger",
    "claim",
    "continent",
];

/// Apply character filters to a passage.

/// Apply character filters to a passage.
pub fn apply_filters(text: &str, filters: &crate::config::CharFilters) -> String {
    // First, join all lines with spaces (handles multi-line custom passages)
    let result = text.lines().collect::<Vec<_>>().join(" ");

    if filters.letters_only {
        // Keep only ASCII letters and spaces
        let result = result
            .chars()
            .filter(|c| c.is_ascii_alphabetic() || c.is_whitespace())
            .collect::<String>();
        // Collapse multiple spaces
        result.split_whitespace().collect::<Vec<_>>().join(" ")
    } else {
        let mut result = result;
        if filters.no_capitals {
            result = result.to_lowercase();
        }
        if filters.no_punctuation {
            result = result
                .chars()
                .filter(|c| !c.is_ascii_punctuation())
                .collect();
        }
        if filters.no_numbers {
            result = result.chars().filter(|c| !c.is_ascii_digit()).collect();
        }
        // Collapse multiple spaces
        result.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

/// Pick a random passage, applying filters if provided.
#[allow(dead_code)]
pub fn pick_passage() -> String {
    pick_passage_with_filters(&crate::config::CharFilters::default())
}

/// Pick a random passage with character filters applied.
pub fn pick_passage_with_filters(filters: &crate::config::CharFilters) -> String {
    let passage = pick_raw_passage();
    apply_filters(&passage, filters)
}

/// Pick a raw passage without filters.
fn pick_raw_passage() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let salt = PICK_COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut hasher = DefaultHasher::new();
    millis.hash(&mut hasher);
    salt.hash(&mut hasher);
    let index = hasher.finish() as usize % PASSAGES.len();
    PASSAGES[index].to_string()
}

/// Punctuation marks for punctuation mode.
const PUNCTUATION: &[&str] = &[
    ",", ".", "!", "?", ";", ":", "\"", "'", "(", ")", "[", "]", "{", "}", "-", "_", "...",
];

/// Generate a random word passage with the specified word count.
pub fn generate_random_words(
    word_count: usize,
    filters: &crate::config::CharFilters,
    punctuation_mode: bool,
    numbers_mode: bool,
) -> String {
    let mut rng = rand::thread_rng();
    let mut words = Vec::with_capacity(word_count);

    for i in 0..word_count {
        // Pick a random common word
        let word = COMMON_WORDS[rng.gen_range(0..COMMON_WORDS.len())];

        // Apply filters to the word
        let mut filtered_word = apply_filters(word, filters);

        // Optionally add punctuation
        if punctuation_mode && rng.gen_bool(0.1) {
            let punct = PUNCTUATION[rng.gen_range(0..PUNCTUATION.len())];
            filtered_word.push_str(punct);
        }

        // Optionally add numbers
        if numbers_mode && rng.gen_bool(0.05) {
            let num = rng.gen_range(0..100).to_string();
            filtered_word.push_str(&num);
        }

        words.push(filtered_word);

        // Add some sentence-ending punctuation occasionally
        if punctuation_mode
            && i > 0
            && i % rng.gen_range(8..15) == 0
            && rng.gen_bool(0.3)
            && let Some(last) = words.last_mut()
        {
            last.push_str(". ");
        }
    }

    // Capitalize first word if not filtering capitals
    if !filters.no_capitals
        && !filters.letters_only
        && let Some(first) = words.first_mut()
        && let Some(c) = first.chars().next()
    {
        *first = c.to_uppercase().collect::<String>() + &first[1..];
    }

    words.join(" ")
}

/// Get the number of bundled passages.
#[allow(dead_code)]
pub fn passage_count() -> usize {
    PASSAGES.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::CharFilters;

    #[test]
    fn passage_count_at_least_20() {
        assert!(
            passage_count() >= 20,
            "Expected at least 20 passages, got {}",
            passage_count()
        );
    }

    #[test]
    fn all_passages_have_at_least_30_words() {
        for (idx, passage) in PASSAGES.iter().enumerate() {
            let word_count = passage.split_whitespace().count();
            assert!(
                word_count >= 30,
                "Passage {} has only {} words, expected at least 30: '{}'",
                idx,
                word_count,
                passage
            );
        }
    }

    #[test]
    fn picked_passage_is_valid() {
        let p = pick_passage();
        assert!(!p.is_empty());
        assert!(
            PASSAGES.iter().any(|s| **s == p),
            "picked passage not found in collection"
        );
    }

    #[test]
    fn apply_filters_joins_multiple_lines() {
        let filters = CharFilters::default();
        let result = apply_filters("line one\nline two\nline three", &filters);
        assert_eq!(result, "line one line two line three");
    }

    #[test]
    fn apply_filters_no_capitals() {
        let filters = CharFilters {
            no_capitals: true,
            ..Default::default()
        };
        let result = apply_filters("Hello World!", &filters);
        assert_eq!(result, "hello world!");
    }

    #[test]
    fn apply_filters_no_punctuation() {
        let filters = CharFilters {
            no_punctuation: true,
            ..Default::default()
        };
        let result = apply_filters("Hello, World!", &filters);
        assert_eq!(result, "Hello World");
    }

    #[test]
    fn apply_filters_no_numbers() {
        let filters = CharFilters {
            no_numbers: true,
            ..Default::default()
        };
        let result = apply_filters("Test 123", &filters);
        assert_eq!(result, "Test");
    }

    #[test]
    fn apply_filters_letters_only() {
        let filters = CharFilters {
            letters_only: true,
            ..Default::default()
        };
        let result = apply_filters("Hello, World! 123", &filters);
        assert_eq!(result, "Hello World");
    }

    #[test]
    fn generate_random_words_basic() {
        let filters = CharFilters::default();
        let words = generate_random_words(10, &filters, false, false);
        let count = words.split_whitespace().count();
        assert_eq!(count, 10);
    }

    #[test]
    fn generate_random_words_with_punctuation() {
        let filters = CharFilters::default();
        let words = generate_random_words(50, &filters, true, false);
        // Should have some punctuation (with 10% chance per word, 50 words = very likely)
        // But since it's random, just check it generates the right word count
        let count = words.split_whitespace().count();
        assert_eq!(count, 50);
    }
}
