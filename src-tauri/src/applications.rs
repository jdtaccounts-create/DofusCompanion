#[derive(Clone, Copy)]
pub(crate) struct ApplicationDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub repository: &'static str,
    pub endpoint: &'static str,
    pub public_key: &'static str,
    pub icon_url: &'static str,
    pub preview_url: &'static str,
}

pub(crate) const APPLICATIONS: &[ApplicationDefinition] = &[
    ApplicationDefinition {
        id: "BuildPlanner",
        name: "BuildPlanner",
        description: "Création et comparaison de builds.",
        repository: "BuildPlanner",
        endpoint: "https://github.com/jdtaccounts-create/BuildPlanner/releases/latest/download/latest.json",
        public_key: "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDFBRTk0Q0Q5MzEwNTJFOUQKUldTZExnVXgyVXpwR2k2RVM5aXBETkh6TncvaXpoZGxRQ09BSFdHRENOSnNzb3FEdXF5L0hxdDIK",
        icon_url: "https://raw.githubusercontent.com/jdtaccounts-create/BuildPlanner/master/src-tauri/icons/icon.png",
        preview_url: "https://raw.githubusercontent.com/jdtaccounts-create/BuildPlanner/master/public/launcher-preview.webp",
    },
    ApplicationDefinition {
        id: "CraftPlanner",
        name: "CraftPlanner",
        description: "Planification de crafts et de ressources.",
        repository: "CraftPlanner",
        endpoint: "https://github.com/jdtaccounts-create/CraftPlanner/releases/latest/download/latest.json",
        // Keep this key in sync with the current release signer in CraftPlanner.
        public_key: "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDgzODE1NTc0NzlBQURCMjUKUldRbDI2cDVkRldCZzIxQitsQlpqcTVtbVBrS2lTTjNNV2ZML2F5b0QyUCtvYkludzVhdVhIVDMK",
        icon_url: "https://raw.githubusercontent.com/jdtaccounts-create/CraftPlanner/main/src-tauri/icons/icon.png",
        preview_url: "https://raw.githubusercontent.com/jdtaccounts-create/CraftPlanner/main/public/launcher-preview.webp",
    },
    ApplicationDefinition {
        id: "Almanax",
        name: "Almanax",
        description: "Préparation des offrandes sur une période.",
        repository: "Almanax",
        endpoint: "https://github.com/jdtaccounts-create/Almanax/releases/latest/download/latest.json",
        // Keep this key in sync with the current release signer in Almanax.
        public_key: "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDQyMDJCRDI1RDk0OTIwMTIKUldRU0lFblpKYjBDUWw4clZCYmNsTzNCMVNZWFFmMzE2QXJKMXZtYjBnNFE0Zm5vNnlFUUhpTWkK",
        icon_url: "https://raw.githubusercontent.com/jdtaccounts-create/Almanax/main/src-tauri/icons/icon.png",
        preview_url: "https://raw.githubusercontent.com/jdtaccounts-create/Almanax/main/public/launcher-preview.webp",
    },
    ApplicationDefinition {
        id: "QuestPlanner",
        name: "QuestPlanner",
        description: "Suivi des quêtes et de leurs objectifs.",
        repository: "QuestPlanner",
        endpoint: "https://github.com/jdtaccounts-create/QuestPlanner/releases/latest/download/latest.json",
        // Keep this key in sync with the current release signer in QuestPlanner.
        public_key: "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDYwNEY1NzEzRkJFODhGNDgKUldSSWorajdFMWRQWUVxUUNVS3FlUnlBeEZid1FEQ08xOStKV05HUnFzM29EZ3dpLzNpSm5JM3gK",
        icon_url: "https://raw.githubusercontent.com/jdtaccounts-create/QuestPlanner/main/src-tauri/icons/icon.png",
        preview_url: "https://raw.githubusercontent.com/jdtaccounts-create/QuestPlanner/main/public/launcher-preview.webp",
    },
];

pub(crate) fn find_application(id: &str) -> Option<&'static ApplicationDefinition> {
    APPLICATIONS.iter().find(|application| application.id == id)
}
