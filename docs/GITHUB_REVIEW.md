# Branches et PR de revue

Les changements sont poussés dans les dépôts existants et présentés en PR brouillon.
Aucune PR n’est fusionnée; les branches principales, les noms et la visibilité des
dépôts restent inchangés.

| Projet | PR brouillon | Branche | Contenu |
|---|---|---|---|
| [DofusCompanion](https://github.com/jdtaccounts-create/DofusCompanion/tree/codex/compact-launcher-auto-update) | [#1](https://github.com/jdtaccounts-create/DofusCompanion/pull/1) | `codex/compact-launcher-auto-update` | Launcher compact, préférences par app, téléchargement automatique vérifié et installation différée. |
| [DofusCompanionUI](https://github.com/jdtaccounts-create/DofusCompanionUI/tree/codex/planners-ui-rebuild) | [#1](https://github.com/jdtaccounts-create/DofusCompanionUI/pull/1) | `codex/planners-ui-rebuild` | Plan de composants Planner et `DcCheckControl` / `DcItemAction`, tous deux expérimentaux en attente de revue. |
| [BuildPlanner](https://github.com/jdtaccounts-create/BuildPlanner/tree/codex/dofuscompanion-data-owner) | [#1](https://github.com/jdtaccounts-create/BuildPlanner/pull/1) | `codex/dofuscompanion-data-owner` | Migration des données communes; BuildPlanner n’est pas reconstruit de zéro. |
| [CraftPlanner](https://github.com/jdtaccounts-create/CraftPlanner/tree/codex/dofuscompanion-data-owner) | [#1](https://github.com/jdtaccounts-create/CraftPlanner/pull/1) | `codex/dofuscompanion-data-owner` | Refonte de l’interface et délégation des données et mises à jour à DofusCompanion. |
| [Almanax](https://github.com/jdtaccounts-create/Almanax/tree/codex/dofuscompanion-data-owner) | [#1](https://github.com/jdtaccounts-create/Almanax/pull/1) | `codex/dofuscompanion-data-owner` | Refonte de l’interface et délégation des données et mises à jour à DofusCompanion. |
| [QuestPlanner](https://github.com/jdtaccounts-create/QuestPlanner/tree/codex/dofuscompanion-data-owner) | [#1](https://github.com/jdtaccounts-create/QuestPlanner/pull/1) | `codex/dofuscompanion-data-owner` | Refonte de l’interface et délégation des données et mises à jour; import de quêtes toujours suspendu. |

`DofusCompanionUI` reste le dépôt de référence des tokens et primitives. La PR
UI propose deux contrôles expérimentaux utilisés par les PR des trois planners;
ils ne sont pas déclarés conformes. `DofusCompanionSync` reste le moteur canonique
existant et sa branche distante n’a pas été modifiée. Il n’y a pas de nouveaux
dépôts à renommer ni de copie à publier sous un autre nom.

Pour exécuter les workflows Windows en gardant les dépôts privés, ajoute le
secret Actions DOFUSCOMPANION_UI_READ_TOKEN dans DofusCompanion, BuildPlanner,
CraftPlanner, Almanax et QuestPlanner. C’est un fine-grained PAT donnant
uniquement Contents: Read au dépôt DofusCompanionUI. Les workflows n’utilisent
le jeton que pour installer le package, puis retirent l’authentification Git
temporaire.

Les quatre dépôts d’applications restent privés jusqu’à la fin du chantier,
conformément à la décision humaine. Leurs URL brutes d’icônes et d’aperçus ne
seront accessibles au launcher des utilisateurs qu’après publication publique.
Le dépôt historique Stasis est exclu du périmètre et n’a pas de branche ici.
