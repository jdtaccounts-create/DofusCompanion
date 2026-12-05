# État de publication — 5 décembre 2026

| Projet | État du code | Release et accès |
|---|---|---|
| [DofusCompanion](https://github.com/jdtaccounts-create/DofusCompanion) | PR #1 fusionnée sur `main`. Le build Windows a réussi. | `v0.1.0` publiée avec installateur NSIS, signature et `latest.json`. Le dépôt est encore privé. |
| [DofusCompanionUI](https://github.com/jdtaccounts-create/DofusCompanionUI) | PR #1 fusionnée sur `master`. `DcCheckControl` et `DcItemAction` restent expérimentaux; validation visuelle humaine en attente. | Dépôt encore privé; requis par les applications via le paquet Git. |
| [BuildPlanner](https://github.com/jdtaccounts-create/BuildPlanner) | PR #1 reste ouverte en brouillon. Windows CI a produit l’installateur de test de la version `0.1.0`. La release et la fusion restent à faire. | Pas de release. Le dépôt est privé. Le contrôle `agent:startup` exige `D:\GitHub\BuildPlanner`; il échoue dans le checkout Cloud `/workspace/BuildPlanner-launcher-migration`. |
| [CraftPlanner](https://github.com/jdtaccounts-create/CraftPlanner) | PR #1 fusionnée; version `0.1.12`. Les deux builds Windows CI ont réussi et produit des installateurs de test. | Tag `v0.1.12` poussé. La release signée a échoué avant le build, car le secret Actions `TAURI_SIGNING_PRIVATE_KEY` manque. `v0.1.11` reste la dernière release publiée. |
| [Almanax](https://github.com/jdtaccounts-create/Almanax) | PR #1 fusionnée; version `0.1.21`. Les deux builds Windows CI ont réussi et produit des installateurs de test. | Tag `v0.1.21` poussé. La release signée a échoué avant le build, car le secret Actions `TAURI_SIGNING_PRIVATE_KEY` manque. `v0.1.20` reste la dernière release publiée. |
| [QuestPlanner](https://github.com/jdtaccounts-create/QuestPlanner) | PR #1 fusionnée; version `0.1.20`. Les builds Windows CI ont réussi et produit des installateurs de test. | Tag `v0.1.20` poussé. La release signée a échoué avant le build, car le secret Actions `TAURI_SIGNING_PRIVATE_KEY` manque. `v0.1.19` reste la dernière release publiée. |

## Accès public et signatures

CraftPlanner, Almanax et QuestPlanner sont publics. DofusCompanion,
DofusCompanionUI et BuildPlanner sont privés. La demande de changement de
visibilité a reçu HTTP 403 avec la connexion GitHub disponible ici; un owner doit
passer chaque dépôt par **Settings → General → Danger Zone → Change visibility**.
Les releases privées ne sont pas téléchargeables anonymement depuis le launcher.

Le secret `DOFUSCOMPANION_UI_READ_TOKEN` permet aux workflows Windows de lire le
dépôt UI privé; les builds récents l’ont utilisé avec succès. Une fois
DofusCompanionUI public, ce secret n’est plus nécessaire aux builds.

Les releases des applications utilisent des clés updater propres à chaque dépôt;
elles ne peuvent pas réutiliser la clé de DofusCompanion. Il faut configurer le
secret Actions `TAURI_SIGNING_PRIVATE_KEY` dans chaque dépôt avec la clé privée
correspondant à son `pubkey`. Les workflows échoués de CraftPlanner, Almanax et
QuestPlanner peuvent être relancés après cet ajout; leurs tags existent déjà.
Les clés chiffrées utilisent aussi `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

## Limites de validation

- `DcCheckControl` et `DcItemAction` ne sont pas déclarés conformes ni `COVERED`;
  leur validation visuelle par l’humain reste à faire.
- L’import des quêtes de QuestPlanner demeure suspendu tant que la source de
  vérité de chaque quête n’est pas spécifiée.
- Stasis n’est pas inclus dans le launcher ni dans cette publication.
