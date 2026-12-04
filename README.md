# DofusCompanion

DofusCompanion est le launcher prévu pour les applications DOFUS du compte
`jdtaccounts-create`. Il doit aussi devenir le propriétaire des données communes
consommées par ces applications, conservées sous
`%LOCALAPPDATA%\DofusCompanionData`.

L’interface du launcher est en cours de refonte comme un petit lanceur
horizontal, composé avec les primitives stables et les tokens de
`DofusCompanionUI`. L’audit des dépôts sources, les contrats observés et le
travail restant sont consignés dans :

- [`PROJECT_STATE.md`](PROJECT_STATE.md) — état de reprise et prochaines étapes ;
- [`docs/IMPLEMENTATION_STATUS.md`](docs/IMPLEMENTATION_STATUS.md) — code livré dans le dépôt et validations ;
- [`docs/REPOSITORY_AUDIT.md`](docs/REPOSITORY_AUDIT.md) — dépôts et faits vérifiés ;
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — architecture de transition proposée ;
- [`docs/GITHUB_REVIEW.md`](docs/GITHUB_REVIEW.md) — branches de revue sur les dépôts existants.

L’import des quêtes reste en attente tant que la règle de source par quête
n’est pas identifiée. Les dépôts applicatifs resteront privés pendant le
chantier et seront rendus publics à sa fin, selon la décision de l’utilisateur.
Le launcher lit les endpoints `latest.json` GitHub et vérifie chaque
installateur avec la clé publique propre à l’application, sans jeton GitHub.
BuildPlanner doit d’abord publier une release compatible. Les préférences
locales permettent de choisir téléchargement et installation automatiques
pour chaque application et pour le launcher. La première installation d’une
application reste volontaire.

Les icônes et futures captures de présentation sont servies depuis le dépôt de
chaque application ; le launcher ne garde pas de copie des icônes. Tant que
les dépôts sont privés, il affiche un monogramme de remplacement. Les mises à
jour signées et leur redémarrage devront encore être validés avec un build et
des releases Windows accessibles.

Voir [`PROJECT_STATE.md`](PROJECT_STATE.md) avant de reprendre le chantier.
La compilation Windows et le bundle NSIS sont définis dans
[`windows-ci.yml`](.github/workflows/windows-ci.yml) ; le workflow ne publie
pas d’artefact.
