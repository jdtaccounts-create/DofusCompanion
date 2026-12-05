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
        public_key: "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDUzMzQyNDU0RTZFMUNENkIKUldScnplSG1WQ1EwVXpmSElFQ3k1QmJsUkhmOTJCZzlYVlhubW0yUmttU1o4MEZhemdMaHdUUFQK",
        icon_url: "https://raw.githubusercontent.com/jdtaccounts-create/CraftPlanner/main/src-tauri/icons/icon.png",
        preview_url: "https://raw.githubusercontent.com/jdtaccounts-create/CraftPlanner/main/public/launcher-preview.webp",
    },
    ApplicationDefinition {
        id: "Almanax",
        name: "Almanax",
        description: "Préparation des offrandes sur une période.",
        repository: "Almanax",
        endpoint: "https://github.com/jdtaccounts-create/Almanax/releases/latest/download/latest.json",
        public_key: "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDRGN0RGMjJBMkI0QUNCNzQKUldSMHkwb3JLdko5VDRZY1FhTGN2bUYxSHJUWllYMU8yQUR3bHZ0cWJWRGxiWXN4OW55dTNjRlkK",
        icon_url: "https://raw.githubusercontent.com/jdtaccounts-create/Almanax/main/src-tauri/icons/icon.png",
        preview_url: "https://raw.githubusercontent.com/jdtaccounts-create/Almanax/main/public/launcher-preview.webp",
    },
    ApplicationDefinition {
        id: "QuestPlanner",
        name: "QuestPlanner",
        description: "Suivi des quêtes et de leurs objectifs.",
        repository: "QuestPlanner",
        endpoint: "https://github.com/jdtaccounts-create/QuestPlanner/releases/latest/download/latest.json",
        public_key: "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDFDRDQwRTRDMURENTM4QTcKUldTbk9OVWRUQTdVSEh3cXNpRlBWMmk3OVRDZG5XZjFkd0tqSjJYWTBVbmJhWUQ0VUlpaFhiUm4K",
        icon_url: "https://raw.githubusercontent.com/jdtaccounts-create/QuestPlanner/main/src-tauri/icons/icon.png",
        preview_url: "https://raw.githubusercontent.com/jdtaccounts-create/QuestPlanner/main/public/launcher-preview.webp",
    },
];

pub(crate) fn find_application(id: &str) -> Option<&'static ApplicationDefinition> {
    APPLICATIONS.iter().find(|application| application.id == id)
}
