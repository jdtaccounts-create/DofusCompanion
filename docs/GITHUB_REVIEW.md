# Branches de revue

Ces changements sont préparés sur des branches des dépôts existants. Les
branches principales ne sont pas modifiées, aucun dépôt n’est renommé et
aucune visibilité ou release n’est changée. Il n’y a pas encore de pull request
ni de merge : les branches sont accessibles directement pour revue.

| Projet | Branche de revue | Contenu |
|---|---|---|
| [DofusCompanion](https://github.com/jdtaccounts-create/DofusCompanion/tree/codex/compact-launcher-auto-update) | `codex/compact-launcher-auto-update` | Launcher compact, préférences par app, téléchargement automatique vérifié et installation différée. |
| [DofusCompanionUI](https://github.com/jdtaccounts-create/DofusCompanionUI/tree/codex/planners-ui-rebuild) | `codex/planners-ui-rebuild` | Plan de composants Planner et deux composants exploratoires en attente de revue de conformité. |
| [BuildPlanner](https://github.com/jdtaccounts-create/BuildPlanner/tree/codex/dofuscompanion-data-owner) | `codex/dofuscompanion-data-owner` | Migration vers les données possédées par DofusCompanion ; BuildPlanner n’est pas reconstruit de zéro. |
| [CraftPlanner](https://github.com/jdtaccounts-create/CraftPlanner/tree/codex/dofuscompanion-data-owner) | `codex/dofuscompanion-data-owner` | Refonte locale de l’interface et migration des données. |
| [Almanax](https://github.com/jdtaccounts-create/Almanax/tree/codex/dofuscompanion-data-owner) | `codex/dofuscompanion-data-owner` | Refonte locale de l’interface et migration des données. |
| [QuestPlanner](https://github.com/jdtaccounts-create/QuestPlanner/tree/codex/dofuscompanion-data-owner) | `codex/dofuscompanion-data-owner` | Refonte locale de l’interface et migration des données ; import de quêtes toujours suspendu. |

`DofusCompanionUI` reste le dépôt de référence des tokens et primitives. Le
code du launcher et les chantiers applicatifs sont des propositions séparées
dans leurs dépôts existants, pas des copies publiées sous de nouveaux noms.

Les quatre dépôts d’applications restent privés jusqu’à la fin du chantier,
conformément à la décision humaine. Leurs URL brutes d’icônes et d’aperçus ne
seront accessibles au launcher des utilisateurs qu’après publication publique.
Le dépôt historique Stasis est exclu du périmètre et n’a pas de branche ici.
