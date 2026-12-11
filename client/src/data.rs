//! Static content: ranches, people, conversation cards, and train stages.
//!
//! Everything here is deliberately data-oriented and deterministic. The tone
//! is an adult, suggestive comic: flirty, consensual, and never explicit.

pub const RANCH_COUNT: usize = 6;

#[allow(clippy::enum_variant_names)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hat {
    None,
    WideBrim,
    Newsboy,
    HardHat,
    SilverBrim,
    SunHat,
    Goggles,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accessory {
    None,
    Glasses,
    Bandana,
    Earring,
    Tie,
    Flower,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HairStyle {
    Short,
    Long,
    Bun,
    Bald,
    Curls,
    Bob,
}

#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub skin: (u8, u8, u8),
    pub hair: (u8, u8, u8),
    pub shirt: (u8, u8, u8),
    pub hat: Hat,
    pub accessory: Accessory,
    pub hair_style: HairStyle,
}

#[derive(Clone, Copy, Debug)]
pub struct Person {
    pub name: &'static str,
    pub role: &'static str,
    pub bio: &'static str,
    /// style, buff, wit, heart — each 0..=5 comic pips
    pub stats: [u8; 4],
    pub look: Look,
    pub cowboy: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct TalkOption {
    pub text: &'static str,
    pub score: i8,
    pub reaction: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct TalkCard {
    pub prompt: &'static str,
    pub options: &'static [TalkOption],
}

#[derive(Clone, Copy, Debug)]
pub struct RanchArt {
    pub sky: (u8, u8, u8),
    pub sun: (u8, u8, u8),
    pub hill_back: (u8, u8, u8),
    pub hill_front: (u8, u8, u8),
    pub building: (u8, u8, u8),
    pub roof: (u8, u8, u8),
    pub accent: (u8, u8, u8),
}

#[derive(Clone, Copy, Debug)]
pub struct Ranch {
    pub name: &'static str,
    pub subtitle: &'static str,
    pub intro: &'static str,
    pub art: RanchArt,
    pub owner: Person,
    pub cowboys: &'static [Person],
    pub cards: &'static [TalkCard],
}

#[derive(Clone, Copy, Debug)]
pub struct StageSpec {
    pub name: &'static str,
    pub tagline: &'static str,
    /// Base cruising speed in abstract units/second.
    pub speed: f32,
    /// Multiplier applied to fire decay.
    pub burn: f32,
    pub body: (u8, u8, u8),
    pub accent: (u8, u8, u8),
}

// ---------------------------------------------------------------------------
// Trains
// ---------------------------------------------------------------------------

pub const STAGES: [StageSpec; 6] = [
    StageSpec {
        name: "OLD BESS",
        tagline: "A coal-hungry 4-4-0 with more heart than horsepower.",
        speed: 52.0,
        burn: 1.00,
        body: (58, 49, 43),
        accent: (183, 65, 14),
    },
    StageSpec {
        name: "TWIN STACK",
        tagline: "New tubes, a double stack, and a whistle you feel in your teeth.",
        speed: 61.0,
        burn: 0.92,
        body: (46, 74, 66),
        accent: (217, 164, 65),
    },
    StageSpec {
        name: "COMPOUND QUEEN",
        tagline: "Compound expansion. Every puff does twice the work.",
        speed: 72.0,
        burn: 0.82,
        body: (92, 40, 38),
        accent: (232, 185, 96),
    },
    StageSpec {
        name: "DIESEL DAME",
        tagline: "Oil-fired and smooth. Fewer shovels, more miles.",
        speed: 84.0,
        burn: 0.68,
        body: (47, 58, 74),
        accent: (196, 78, 53),
    },
    StageSpec {
        name: "CURRENT KING",
        tagline: "Catenary up, current on. The rails hum before you arrive.",
        speed: 98.0,
        burn: 0.50,
        body: (190, 199, 204),
        accent: (58, 137, 166),
    },
    StageSpec {
        name: "BULLET EXPRESS",
        tagline: "A white-and-red streak. The future has a cab and a love seat.",
        speed: 122.0,
        burn: 0.36,
        body: (237, 234, 226),
        accent: (196, 31, 54),
    },
];

// ---------------------------------------------------------------------------
// Ranches and people
// ---------------------------------------------------------------------------

const MABEL: Person = Person {
    name: "MABEL DUST",
    role: "OWNER, DUSTY GULCH",
    bio: "A cattle-and-coal operator with a ledger in one hand and a scoop in the other. Nothing soft about her except the way she looks at a well-kept engine.",
    stats: [2, 1, 2, 2],
    look: Look {
        skin: (194, 146, 108),
        hair: (94, 64, 43),
        shirt: (92, 110, 128),
        hat: Hat::WideBrim,
        accessory: Accessory::None,
        hair_style: HairStyle::Long,
    },
    cowboy: false,
};

const ROSALIND: Person = Person {
    name: "ROSALIND CACTUS",
    role: "OWNER, CACTUS BLUFF",
    bio: "Runs a cattle empire and a lending library from the same office. Twice as sharp as the cactus on the sign, and twice as hard to impress.",
    stats: [4, 2, 5, 3],
    look: Look {
        skin: (160, 108, 78),
        hair: (43, 35, 30),
        shirt: (56, 99, 82),
        hat: Hat::None,
        accessory: Accessory::Glasses,
        hair_style: HairStyle::Bun,
    },
    cowboy: false,
};

const JUNO: Person = Person {
    name: "JUNO IRON",
    role: "OWNER, IRON MESA",
    bio: "Bends steel for a living and hearts for sport. The forge is hot. The woman is hotter. Subtlety was never the point.",
    stats: [4, 4, 3, 4],
    look: Look {
        skin: (119, 78, 57),
        hair: (28, 26, 24),
        shirt: (129, 55, 38),
        hat: Hat::HardHat,
        accessory: Accessory::Bandana,
        hair_style: HairStyle::Bald,
    },
    cowboy: false,
};

const VIVIEN: Person = Person {
    name: "VIVIEN SILVER",
    role: "OWNER, SILVER CREEK",
    bio: "Owns the water rights, the bank, and half the county's attention. Her smile is expensive. Everything about her is.",
    stats: [5, 3, 5, 3],
    look: Look {
        skin: (207, 167, 131),
        hair: (199, 202, 197),
        shirt: (58, 80, 92),
        hat: Hat::SilverBrim,
        accessory: Accessory::Earring,
        hair_style: HairStyle::Bob,
    },
    cowboy: false,
};

const SIERRA: Person = Person {
    name: "SIERRA ASPEN",
    role: "OWNER, ASPEN HEIGHTS",
    bio: "Turned a mountain lodge into the last word in luxury. The sheets are silk. The coffee is strong. The company is warmer still.",
    stats: [5, 4, 4, 5],
    look: Look {
        skin: (221, 174, 137),
        hair: (74, 43, 30),
        shirt: (119, 63, 92),
        hat: Hat::SunHat,
        accessory: Accessory::Flower,
        hair_style: HairStyle::Curls,
    },
    cowboy: false,
};

const NOVA: Person = Person {
    name: "NOVA VOLT",
    role: "OWNER, NEON JUNCTION",
    bio: "Built the first electric line in the West and wired the chandeliers herself. She looks at you like a circuit waiting for a switch.",
    stats: [5, 4, 5, 5],
    look: Look {
        skin: (128, 93, 82),
        hair: (38, 40, 52),
        shirt: (38, 47, 74),
        hat: Hat::Goggles,
        accessory: Accessory::Tie,
        hair_style: HairStyle::Short,
    },
    cowboy: false,
};

const HANK: Person = Person {
    name: "HANK",
    role: "COWBOY, CACTUS BLUFF",
    bio: "Quiet. Built like a fence post. Listens like it's a profession.",
    stats: [2, 3, 1, 3],
    look: Look {
        skin: (143, 96, 65),
        hair: (55, 38, 27),
        shirt: (114, 92, 62),
        hat: Hat::Newsboy,
        accessory: Accessory::None,
        hair_style: HairStyle::Short,
    },
    cowboy: true,
};

const TEX: Person = Person {
    name: "TEX",
    role: "COWBOY, IRON MESA",
    bio: "Loud laugh, soft heart. Can lift a calf under each arm and still ask politely.",
    stats: [3, 4, 2, 3],
    look: Look {
        skin: (169, 118, 84),
        hair: (102, 65, 37),
        shirt: (68, 91, 116),
        hat: Hat::WideBrim,
        accessory: Accessory::Bandana,
        hair_style: HairStyle::Short,
    },
    cowboy: true,
};

const AUGUST: Person = Person {
    name: "AUGUST",
    role: "COWBOY, IRON MESA",
    bio: "Gentle giant. Cooks breakfast for the whole bunkhouse and remembers how you take your coffee.",
    stats: [3, 4, 2, 5],
    look: Look {
        skin: (92, 60, 44),
        hair: (26, 24, 22),
        shirt: (141, 106, 52),
        hat: Hat::WideBrim,
        accessory: Accessory::None,
        hair_style: HairStyle::Bald,
    },
    cowboy: true,
};

const COLE: Person = Person {
    name: "COLE",
    role: "COWBOY, SILVER CREEK",
    bio: "Quick hands, quicker mouth. Reads the market pages for fun and somehow makes that charming.",
    stats: [4, 3, 5, 2],
    look: Look {
        skin: (186, 137, 101),
        hair: (36, 30, 27),
        shirt: (72, 88, 75),
        hat: Hat::Newsboy,
        accessory: Accessory::Glasses,
        hair_style: HairStyle::Short,
    },
    cowboy: true,
};

const BEAU: Person = Person {
    name: "BEAU",
    role: "COWBOY, ASPEN HEIGHTS",
    bio: "Knows his angles and his wines. Surprisingly good with horses, unbearably good with a mirror.",
    stats: [5, 4, 3, 3],
    look: Look {
        skin: (206, 159, 119),
        hair: (61, 42, 31),
        shirt: (117, 74, 54),
        hat: Hat::WideBrim,
        accessory: Accessory::Earring,
        hair_style: HairStyle::Curls,
    },
    cowboy: true,
};

const RAFA: Person = Person {
    name: "RAFA",
    role: "COWBOY, ASPEN HEIGHTS",
    bio: "Sends his wages home and remembers birthdays. Devastating without trying.",
    stats: [5, 4, 3, 5],
    look: Look {
        skin: (153, 101, 68),
        hair: (25, 23, 22),
        shirt: (61, 84, 98),
        hat: Hat::None,
        accessory: Accessory::Bandana,
        hair_style: HairStyle::Curls,
    },
    cowboy: true,
};

const DASH: Person = Person {
    name: "DASH",
    role: "COWBOY, NEON JUNCTION",
    bio: "Electrical engineer, championship dancer, terrible at cards. His hands are always warm.",
    stats: [5, 4, 5, 3],
    look: Look {
        skin: (111, 74, 62),
        hair: (30, 28, 28),
        shirt: (48, 80, 116),
        hat: Hat::None,
        accessory: Accessory::Glasses,
        hair_style: HairStyle::Short,
    },
    cowboy: true,
};

const KIT: Person = Person {
    name: "KIT",
    role: "COWBOY, NEON JUNCTION",
    bio:
        "Builds batteries by day and fixes hearts by night. Has never once lost a staring contest.",
    stats: [5, 4, 5, 4],
    look: Look {
        skin: (180, 128, 94),
        hair: (225, 214, 196),
        shirt: (94, 62, 119),
        hat: Hat::None,
        accessory: Accessory::Earring,
        hair_style: HairStyle::Long,
    },
    cowboy: true,
};

const NO_COWBOYS: &[Person] = &[];
const HANK_ONLY: &[Person] = &[HANK];
const IRON_CREW: &[Person] = &[TEX, AUGUST];
const SILVER_CREW: &[Person] = &[COLE];
const ASPEN_CREW: &[Person] = &[BEAU, RAFA];
const NEON_CREW: &[Person] = &[DASH, KIT];

// ---------------------------------------------------------------------------
// Small talk
// ---------------------------------------------------------------------------

const MABEL_CARDS: &[TalkCard] = &[
    TalkCard {
        prompt: "\"You brought Old Bess in without scorching the paint. That takes a steady hand.\"",
        options: &[
            TalkOption {
                text: "Steady hands. Warm heart. Terrible singing.",
                score: 1,
                reaction: "Mabel snorts. \"Keep the singing in the yard.\" The corner of her mouth lifts anyway.",
            },
            TalkOption {
                text: "I just do what the pressure gauge tells me.",
                score: 2,
                reaction: "\"A person who listens to a gauge. Rare as a blue moon.\" She pours you a coffee without asking.",
            },
            TalkOption {
                text: "Anyone could drive this bucket of bolts.",
                score: -1,
                reaction: "\"Old Bess has more manners than you.\" Mabel's boot taps once against the floor.",
            },
        ],
    },
    TalkCard {
        prompt: "\"The last engineer tried to romance me with a poem about coal.\"",
        options: &[
            TalkOption {
                text: "Was it any good?",
                score: 1,
                reaction: "\"It rhymed 'lignite' with 'goodnight'. I've heard worse.\"",
            },
            TalkOption {
                text: "I know a poem about trains. Want to hear it?",
                score: -1,
                reaction: "\"I'll stop you there. I've had enough metre to last a lifetime.\"",
            },
            TalkOption {
                text: "I'd rather ask what you actually like.",
                score: 2,
                reaction: "Mabel blinks, then smiles for real. \"Honesty. That's a start.\"",
            },
        ],
    },
    TalkCard {
        prompt: "\"You're not afraid of a little grease, are you?\"",
        options: &[
            TalkOption {
                text: "Afraid? I grew up in a grease pit.",
                score: 2,
                reaction: "\"Is that a boast or a confession? Either way, I'm listening.\"",
            },
            TalkOption {
                text: "Only of ruining this shirt.",
                score: 1,
                reaction: "\"Then take it off and—\" She pauses. \"—get to work.\"",
            },
            TalkOption {
                text: "I prefer the smell of expensive cologne.",
                score: -1,
                reaction: "Mabel looks at her boots. \"Well. We have different ideas of a good time.\"",
            },
        ],
    },
];

const ROSALIND_CARDS: &[TalkCard] = &[
    TalkCard {
        prompt: "\"Tell me something true. Not charming. True.\"",
        options: &[
            TalkOption {
                text: "I once cried at a train timetable.",
                score: 1,
                reaction: "Rosalind laughs. \"That's either very sad or very funny. I like it.\"",
            },
            TalkOption {
                text: "I haven't slept properly since I was seventeen.",
                score: 2,
                reaction: "She lowers her glasses. \"Well. That's the first honest thing anyone's said to me all week.\"",
            },
            TalkOption {
                text: "I'm the best engineer on this line.",
                score: -1,
                reaction: "\"The best engineers don't have to say so.\" She turns a page with great ceremony.",
            },
        ],
    },
    TalkCard {
        prompt: "\"You strike me as a person who reads the last page first.\"",
        options: &[
            TalkOption {
                text: "Only when I'm worried about the ending.",
                score: 2,
                reaction: "\"Then I'll keep you guessing.\" Rosalind's eyes glint behind her glasses.",
            },
            TalkOption {
                text: "Books are for people with time to burn.",
                score: -1,
                reaction: "\"And yet here you are, burning mine.\"",
            },
            TalkOption {
                text: "I like knowing where the story is headed.",
                score: 1,
                reaction: "\"Careful. You might find out.\"",
            },
        ],
    },
    TalkCard {
        prompt: "\"Hank says you looked at my ledger like it was a love letter.\"",
        options: &[
            TalkOption {
                text: "Numbers are honest. People are complicated.",
                score: 1,
                reaction: "\"And which am I?\" She doesn't look up from the page.",
            },
            TalkOption {
                text: "I was trying to figure out how you afford the coal.",
                score: 2,
                reaction: "\"By charging handsome engineers a toll.\" She taps a column with her pen.",
            },
            TalkOption {
                text: "Hank talks too much.",
                score: -1,
                reaction: "\"Hank talks just enough.\" Rosalind closes the ledger.",
            },
        ],
    },
];

const JUNO_CARDS: &[TalkCard] = &[
    TalkCard {
        prompt: "\"You're staring at my arms. Ask the question.\"",
        options: &[
            TalkOption {
                text: "Do you bend horseshoes on your day off?",
                score: 1,
                reaction: "\"Only when I'm bored. And I've been bored.\" Juno flexes, entirely for her own amusement.",
            },
            TalkOption {
                text: "I was looking at the anvil. Is it that obvious?",
                score: 1,
                reaction: "\"Very. But I like a person with priorities.\" She wipes her hands on a rag.",
            },
            TalkOption {
                text: "I wasn't staring.",
                score: -1,
                reaction: "\"You were. You're doing it again.\" She grins.",
            },
        ],
    },
    TalkCard {
        prompt: "\"Strength isn't about how hard you swing. It's knowing when to stop.\"",
        options: &[
            TalkOption {
                text: "I've never been good at stopping.",
                score: 1,
                reaction: "\"Then I'll teach you. Slowly.\" Juno's hammer rings once.",
            },
            TalkOption {
                text: "Then I've got a lot to learn.",
                score: 2,
                reaction: "\"Lucky you. I'm patient with students.\"",
            },
            TalkOption {
                text: "That sounds like quitter talk.",
                score: -1,
                reaction: "\"That sounds like someone who's never been near a real fire.\"",
            },
        ],
    },
    TalkCard {
        prompt: "\"Tex and August are sweet. Don't let them fool you.\"",
        options: &[
            TalkOption {
                text: "Fool me how?",
                score: 1,
                reaction: "\"They'll be polite to you first.\" Juno grins. \"First.\"",
            },
            TalkOption {
                text: "I think I can handle sweet.",
                score: 2,
                reaction: "\"We'll see. They're big on please and thank you.\"",
            },
            TalkOption {
                text: "I'm only interested in you.",
                score: -1,
                reaction: "\"Then you're missing half the fun.\" She exchanges a look with her cowboys.",
            },
        ],
    },
];

const VIVIEN_CARDS: &[TalkCard] = &[
    TalkCard {
        prompt: "\"Everyone wants something. What do you want, engineer?\"",
        options: &[
            TalkOption {
                text: "A faster train and a longer night.",
                score: 2,
                reaction: "Vivien's laugh is low and genuine. \"Efficient. I approve.\"",
            },
            TalkOption {
                text: "To make an honest living.",
                score: 1,
                reaction: "\"How quaint. And how much is the honest living paying?\"",
            },
            TalkOption {
                text: "I want your water rights.",
                score: -1,
                reaction: "\"Darling, if you wanted a lawsuit, you could have asked.\"",
            },
        ],
    },
    TalkCard {
        prompt: "\"I don't take second-best. Does that intimidate you?\"",
        options: &[
            TalkOption {
                text: "No. I intend to be first.",
                score: 2,
                reaction: "\"Then show me. I don't wait long.\" She lifts her teacup.",
            },
            TalkOption {
                text: "A little.",
                score: 1,
                reaction: "\"Good. Fear keeps a person careful.\"",
            },
            TalkOption {
                text: "Second-best is easier.",
                score: -1,
                reaction: "\"Then I've already lost interest.\"",
            },
        ],
    },
    TalkCard {
        prompt: "\"Cole says you gave him a look. Should I be jealous?\"",
        options: &[
            TalkOption {
                text: "He was asking about your timetable.",
                score: 1,
                reaction: "\"And what did you tell him?\" Vivien's gaze sharpens.",
            },
            TalkOption {
                text: "He's handsome. But he's not you.",
                score: 2,
                reaction: "\"Careful. Flattery is a loan. I expect repayment.\"",
            },
            TalkOption {
                text: "Why? Are you the jealous type?",
                score: -1,
                reaction: "\"I'm the type who owns what she wants. Don't confuse the two.\"",
            },
        ],
    },
];

const SIERRA_CARDS: &[TalkCard] = &[
    TalkCard {
        prompt: "\"You've been on the road a long time. What do you miss most?\"",
        options: &[
            TalkOption {
                text: "Someone asking that.",
                score: 2,
                reaction: "Sierra smiles, soft and slow. \"Then stay a while. I have questions.\"",
            },
            TalkOption {
                text: "A hot bath and a better mattress.",
                score: 1,
                reaction: "\"I can arrange both. Indulge me.\"",
            },
            TalkOption {
                text: "Nothing. The road is enough.",
                score: -1,
                reaction: "\"That's a shame. I'm very good at being missed.\"",
            },
        ],
    },
    TalkCard {
        prompt: "\"Beau and Rafa are joining us later. Is that a problem?\"",
        options: &[
            TalkOption {
                text: "Only if they hog the blankets.",
                score: 2,
                reaction: "Sierra laughs, delighted. \"They will. I promise.\"",
            },
            TalkOption {
                text: "I've never done that before.",
                score: 1,
                reaction: "\"Then we'll be gentle. To start.\"",
            },
            TalkOption {
                text: "I'd rather have you alone.",
                score: -1,
                reaction: "\"Of course you would. But I'm greedy.\"",
            },
        ],
    },
    TalkCard {
        prompt: "\"What's the most beautiful thing you've ever seen?\"",
        options: &[
            TalkOption {
                text: "A sunrise over the rails.",
                score: 1,
                reaction: "\"A romantic. I knew it.\"",
            },
            TalkOption {
                text: "This room. Right now.",
                score: 2,
                reaction: "Sierra leans forward. \"Say that again when the candles are down.\"",
            },
            TalkOption {
                text: "My engine.",
                score: -1,
                reaction: "\"Darling, I can't compete with a boiler. But I'll try.\"",
            },
        ],
    },
];

const NOVA_CARDS: &[TalkCard] = &[
    TalkCard {
        prompt: "\"Your train is beautiful. But is it efficient?\"",
        options: &[
            TalkOption {
                text: "Efficient enough to get here before you changed your mind.",
                score: 1,
                reaction: "\"Bold. I like bold.\"",
            },
            TalkOption {
                text: "I'm rebuilding the firebox for a hotter, cleaner burn.",
                score: 2,
                reaction: "Nova's eyes light up. \"Now you're speaking my language.\"",
            },
            TalkOption {
                text: "Efficiency is overrated.",
                score: -1,
                reaction: "\"Says the person still shoveling coal.\"",
            },
        ],
    },
    TalkCard {
        prompt: "\"Dash and Kit have been arguing about who gets to dance with you first.\"",
        options: &[
            TalkOption {
                text: "Why not both? I have two left feet.",
                score: 2,
                reaction: "Dash and Kit look at each other. Nova grins. \"Perfect answer.\"",
            },
            TalkOption {
                text: "I'll take whoever's the better mechanic.",
                score: 1,
                reaction: "\"Careful. They can both take an engine apart in the dark.\"",
            },
            TalkOption {
                text: "I don't dance.",
                score: -1,
                reaction: "\"Then we'll teach you. It's all about the rhythm.\"",
            },
        ],
    },
    TalkCard {
        prompt: "\"When the bullet train is finished, where will you go?\"",
        options: &[
            TalkOption {
                text: "Wherever the line takes me. But tonight? Nowhere.",
                score: 2,
                reaction: "\"Good. The grid can wait. So can the world.\"",
            },
            TalkOption {
                text: "Farther than anyone has ever gone.",
                score: 1,
                reaction: "\"Ambitious. I'll build you a bigger battery.\"",
            },
            TalkOption {
                text: "I hadn't thought that far.",
                score: -1,
                reaction: "\"Then stay here. I'll think for both of us.\"",
            },
        ],
    },
];

pub const RANCHES: [Ranch; RANCH_COUNT] = [
    Ranch {
        name: "DUSTY GULCH",
        subtitle: "MILE 12 · CATTLE & COAL",
        intro: "Mabel Dust runs Dusty Gulch with a ledger in one hand and a coal scoop in the other. There is nothing soft about her except the way she looks at a well-kept engine.",
        art: RanchArt {
            sky: (166, 196, 205),
            sun: (238, 199, 112),
            hill_back: (154, 125, 86),
            hill_front: (177, 139, 88),
            building: (142, 65, 42),
            roof: (86, 49, 39),
            accent: (217, 164, 65),
        },
        owner: MABEL,
        cowboys: NO_COWBOYS,
        cards: MABEL_CARDS,
    },
    Ranch {
        name: "CACTUS BLUFF",
        subtitle: "MILE 31 · CATTLE & BOOKS",
        intro: "Rosalind Cactus runs a cattle empire and a lending library out of the same office. She is twice as sharp as the cactus on the sign, and twice as hard to impress.",
        art: RanchArt {
            sky: (126, 184, 190),
            sun: (247, 213, 128),
            hill_back: (173, 91, 63),
            hill_front: (196, 118, 78),
            building: (199, 178, 139),
            roof: (107, 63, 48),
            accent: (65, 126, 104),
        },
        owner: ROSALIND,
        cowboys: HANK_ONLY,
        cards: ROSALIND_CARDS,
    },
    Ranch {
        name: "IRON MESA",
        subtitle: "MILE 58 · STEEL & FORGE",
        intro: "Juno Iron bends steel for a living and hearts for sport. The forge is hot. The woman is hotter. She is not subtle about it, and neither are her cowboys.",
        art: RanchArt {
            sky: (221, 147, 92),
            sun: (245, 204, 105),
            hill_back: (112, 66, 55),
            hill_front: (148, 83, 55),
            building: (88, 73, 65),
            roof: (54, 48, 44),
            accent: (232, 122, 45),
        },
        owner: JUNO,
        cowboys: IRON_CREW,
        cards: JUNO_CARDS,
    },
    Ranch {
        name: "SILVER CREEK",
        subtitle: "MILE 84 · WATER & MONEY",
        intro: "Vivien Silver owns the water rights, the bank, and half the county's attention. Her smile is expensive. Everything about her is. Cole, her right hand, is the only thing she doesn't keep behind glass.",
        art: RanchArt {
            sky: (186, 205, 215),
            sun: (243, 235, 210),
            hill_back: (122, 136, 133),
            hill_front: (93, 123, 112),
            building: (226, 225, 215),
            roof: (66, 89, 97),
            accent: (58, 137, 166),
        },
        owner: VIVIEN,
        cowboys: SILVER_CREW,
        cards: VIVIEN_CARDS,
    },
    Ranch {
        name: "ASPEN HEIGHTS",
        subtitle: "MILE 110 · LUXURY & SILK",
        intro: "Sierra Aspen turned a mountain lodge into the last word in luxury. The sheets are silk. The coffee is strong. Beau and Rafa are already setting an extra place at the table.",
        art: RanchArt {
            sky: (196, 162, 193),
            sun: (250, 209, 147),
            hill_back: (113, 87, 118),
            hill_front: (81, 69, 94),
            building: (156, 105, 97),
            roof: (70, 49, 58),
            accent: (230, 183, 96),
        },
        owner: SIERRA,
        cowboys: ASPEN_CREW,
        cards: SIERRA_CARDS,
    },
    Ranch {
        name: "NEON JUNCTION",
        subtitle: "MILE 140 · ELECTRICITY & TOMORROW",
        intro: "Nova Volt built the first electric line in the West and wired the chandeliers herself. She looks at you like a circuit waiting for a switch. Dash and Kit are already arguing about who gets to dance first.",
        art: RanchArt {
            sky: (42, 44, 72),
            sun: (238, 230, 192),
            hill_back: (53, 51, 84),
            hill_front: (33, 40, 62),
            building: (39, 55, 70),
            roof: (24, 30, 43),
            accent: (72, 219, 218),
        },
        owner: NOVA,
        cowboys: NEON_CREW,
        cards: NOVA_CARDS,
    },
];

pub fn ranch(index: u8) -> &'static Ranch {
    &RANCHES[(index as usize).min(RANCH_COUNT - 1)]
}

pub fn stage(index: u8) -> &'static StageSpec {
    &STAGES[(index as usize).min(STAGES.len() - 1)]
}

pub fn partner_count(index: u8) -> usize {
    1 + ranch(index).cowboys.len()
}

pub fn all_people(index: u8) -> impl Iterator<Item = &'static Person> {
    let ranch = ranch(index);
    std::iter::once(&ranch.owner).chain(ranch.cowboys.iter())
}
