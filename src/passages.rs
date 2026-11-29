//! Locally bundled English prose passages for the typing test.
//! Extend this collection by appending to `PASSAGES` below.

const PASSAGES: &[&str] = &[
    "The old lighthouse stood at the edge of the cliff, its weathered stones bearing witness to countless storms that had battered the coastline over the centuries. Sailors still relied on its beam to guide them safely through the treacherous waters that surrounded the small harbor town nestled below.",
    "Morning light filtered through the canopy of ancient oak trees, casting dappled shadows across the mossy forest floor. A gentle breeze carried the sweet scent of wildflowers drifting up from the meadow beyond, while somewhere in the distance a solitary robin began its cheerful song to greet the new day.",
    "The library was a temple of knowledge, filled with towering shelves of leather-bound books that held within their pages the accumulated wisdom of generations. Dust motes danced in the golden sunlight streaming through tall arched windows as the old librarian quietly cataloged a recent donation of rare manuscripts.",
    "Coffee steam curled upward from the cracked ceramic mug as she sat by the window watching rain streak down the glass in thin silver rivulets. The café was nearly empty except for a few regulars hunched over laptops and newspapers, finding comfort in the familiar ambient noise of clinking cups and low murmured conversation.",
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
];

pub fn pick_passage() -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::time::{SystemTime, UNIX_EPOCH};

    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let mut hasher = DefaultHasher::new();
    millis.hash(&mut hasher);
    let index = hasher.finish() as usize % PASSAGES.len();
    PASSAGES[index].to_string()
}

#[allow(dead_code)]
pub fn passage_count() -> usize {
    PASSAGES.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passage_count_at_least_15() {
        assert!(
            passage_count() >= 15,
            "Expected at least 15 passages, got {}",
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
}
