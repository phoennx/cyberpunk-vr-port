# Features du fork (phoennx)

Ce fichier liste tout ce que ce fork ajoute à CyberpunkVR Port (upstream :
[dariulone/cyberpunk-vr-port](https://github.com/dariulone/cyberpunk-vr-port)), branche par branche. Il n'existe que
sur le fork, comme `AGENTS.md`, et n'entre dans aucune PR upstream.

État au 2026-11-29, sur la base de l'upstream **0.2.6**.

## Organisation des branches

| Branche | Rôle |
|---|---|
| `main` | Upstream 0.2.6 + les fichiers propres au fork (`AGENTS.md`, ce fichier). Point de départ des `feature/*`. |
| `feature/<nom>` | Une feature ou un correctif par branche, partie de `main`. Source des futures PR upstream (cherry-pick sur une branche propre depuis `upstream/main`). |
| `all-features` | Toutes les features d'avant 0.2.6 réunies (sans les trois dernières, voir le tableau plus bas). |
| `all-features-latest` | `all-features` + upstream 0.2.6 + toutes les features. **C'est la build jouée et déployée.** |

Toutes les options nouvelles sont **désactivées par défaut** (ou à une valeur neutre) : sans y toucher, le jeu se
comporte comme l'upstream. Elles se règlent dans l'overlay F10 et le menu VR, et sont enregistrées dans
`cyberpunkvrport\config\vrport.ini`.

## Vue d'ensemble

| Branche | Option (`vrport.ini`) | Où dans le menu | Défaut | Testé en jeu |
|---|---|---|---|---|
| `feature/weapon-hold-grip` | `xr_weapon_hold_grip` | Weapon holsters > *Hold grip to keep the weapon* | off | oui (pistolet) |
| `feature/reload-trigger-grab` | `xr_reload_trigger_grab` | Physical reload > *Magazine and slide with the trigger* | off | oui |
| `feature/slide-grab-zone` | `xr_slide_grab_zone` | Physical reload > *Grab zone (slide, two hands)* | 100 % | oui |
| `feature/swap-jump-dash` | `xr_swap_jump_dash` | Controls > *Swap jump and dash* | off | à faire |
| `feature/arm-length` | `xr_arm_length_cm` | Hand IK Calibration > *Arm length* | 0 cm | oui (sauf le 3e commit, prise à deux mains) |
| `feature/direct-two-hand-aim` | `xr_two_hand_direct` | Two-handed grip > *Aim between both hands* | off | oui |
| `feature/hand-smoothing-slider` | `xr_hand_smoothing` | Controls > *Hand smoothing* | 100 % | à faire |
| `feature/cyberware-chord-support-grip` | — (correctif) | — | — | à faire |
| `feature/sprint-after-jump` | — (correctif) | — | — | oui |
| `feature/sprint-two-hand-l3` | — (correctif) | — | — | à faire |

Les sept premières sont dans `all-features` et `all-features-latest` ; `sprint-after-jump`, `sprint-two-hand-l3` et
`hand-smoothing-slider` sont seulement dans `all-features-latest`. Aucune PR upstream n'a encore été ouverte.

---

## Armes et mains

### Garder l'arme tant que la gâchette de grip est serrée — `feature/weapon-hold-grip`

**Option :** `xr_weapon_hold_grip` (off par défaut).

Activée, une arme dégainée avec le grip ne reste dans la main que tant que ce grip est serré : ouvrir la main range
l'arme (la copie d'étui retourne à sa place, comme quand on rengaine à l'étui).

- Un dégainage relâché avant que l'arme du jeu n'arrive est rangé à son arrivée (dans les 3 s).
- Une arme prise depuis la roue des armes reste en main jusqu'à ce que le grip soit serré puis relâché une fois.
- Rien n'est rangé si le grip était occupé ailleurs (lancer armé, roue, grenade de ceinture, cigarette), en scène, en
  véhicule, ou si ce grip vient justement de remettre l'arme à un étui.
- Marche avec les étuis immersifs et les étuis simples.

Code : `cvr_settings::weapon_grip`, logique `HoldGrip` dans `mechanics/holster.rs` (5 tests unitaires).

### Chargeur et culasse à la gâchette — `feature/reload-trigger-grab`

**Option :** `xr_reload_trigger_grab` (off par défaut).

Activée, la **gâchette** de la main libre (au lieu de son grip) prend le chargeur (en place, tombé, à la ceinture ou
sur le corps), le tient jusqu'à ce qu'il soit enclenché, et saisit / arme la culasse ou le verrou de toutes les armes,
comme le faisaient déjà les quelques armes configurées avec `grabWith = "trigger"`.

- Le grip près de l'arme reste réservé à la prise à deux mains (qu'un grip sur la culasse déclenchait parfois par
  erreur).
- Culasse et chargeur partagent le même verrou : la pression qui enclenche l'un ne saisit pas l'autre.
- Si la main de visée est libre, sa gâchette n'est pas envoyée au jeu (pas de visée) pendant qu'elle est au chargeur,
  en tient un, ou est sur la culasse. En prise à deux mains, la gâchette garde la visée et ne prend rien.

Code : `cvr_settings::reload_grab`.

### Zone de saisie élargie (culasse et prise à deux mains) — `feature/slide-grab-zone`

**Option :** `xr_slide_grab_zone`, de 100 à 300 % (100 % par défaut = comportement d'origine).

Chaque arme saisit sa culasse dans son propre rayon (`previewRadius` de `reload_data.json` : 5 cm sur la plupart,
5,5 à 8 cm sur quelques-unes), difficile à viser. Le curseur multiplie ce rayon sur toutes les armes : la saisie,
l'aperçu de la pose de main, le repère de portée et l'arbitrage culasse / chargeur. Un chargeur plus proche de la
main que la culasse reste pris en premier.

Le second commit applique le même facteur au rayon de la prise à deux mains (`CyberpunkVR_TwoHandRadius`, 6 cm) :
à 200 %, la prise se fait à 12 cm. Code : `cvr_settings::slide_grab`, `reach_radius()` dans
`cvr-rig/src/vrik/two_hand.rs`.

### Visée entre les deux mains — `feature/direct-two-hand-aim`

**Option :** `xr_two_hand_direct` (off par défaut).

En upstream, c'est la manette de la main d'arme qui vise ; la main de soutien n'ajoute qu'une correction, réduite par
le bras de levier, avec une zone morte de 4°, un filtre de 0,12 s et un plafond de 60°. Mains côte à côte pour voir
l'arme de profil, on dépasse ce plafond et l'arme reste pointée comme si une crosse la tenait.

Activée, les fusils, fusils à pompe et fusils de précision (classes 2 à 4) pointent **sur la ligne entre la main
d'arme et la main de soutien**, entièrement, à chaque frame, comme dans les autres jeux de tir VR. La main d'arme
garde le roulis. Le ressort existant adoucit l'entrée et la sortie de la prise. Les pistolets ne changent pas, pas
plus que le rayon de rupture, le recul et l'accroche de la main de soutien.

Code : `cvr_rig::two_hand_aim::direct_steer` (3 tests), `cvr_settings::two_hand_direct`.

### Longueur des bras — `feature/arm-length`

**Option :** `xr_arm_length_cm`, de -15 à +10 cm (0 par défaut).

Les mains dessinées sont quelques centimètres devant les vraies : deux doigts qui se touchent dans la pièce
apparaissent comme des mains qui se chevauchent. Le *Reach scale* existant ne règle pas ça (il met à l'échelle autour
de la tête). Le curseur fait glisser chaque main **le long de son propre axe**, du poignet à l'articulation du majeur,
là où `pose_hook.rs` construit la cible de la main (`arm.rs` `shift_hand_along_fingers`). Le bras, l'arme tenue, les
étuis, les collisions, les lames et le volant suivent ; les menus, le pointeur laser et les gestes restent sur les
vraies manettes.

- Premier essai (axe -Z du grip) abandonné après test en jeu : les mains montaient et descendaient.
- Troisième commit (`6fa0c0d6`, pas encore testé en jeu) : la prise à deux mains cherche aussi la main de soutien là
  où elle est dessinée, sinon le garde-main l'attrapait à quelques centimètres de sa position visible.

Code : `cvr_settings::arm_length`.

### Curseur de lissage des mains — `feature/hand-smoothing-slider`

**Option :** `xr_hand_smoothing`, de 0 à 200 % (100 % par défaut = comportement d'origine). Onglet Controls.

Le filtre des mains (`cvr-xr/src/publish.rs`, `Filters::smooth`) suit chaque manette avec un retard d'environ
`1 / rate` : ~40 ms sur pistolets et fusils, ~50 ms sur fusils à pompe, ~100 ms sur fusils de précision. Ces taux
n'étaient réglables qu'un par un dans `vrport.ini`. Le curseur règle toutes les classes à la fois : le taux de chaque
classe est divisé par le pourcentage. 50 % divise le retard par deux, **0 % coupe le filtre**, 200 % le double. Les
clés par classe continuent de marcher en dessous.

Un correctif suit (`04ab1c6f`) : les `%` de l'infobulle faisaient planter le jeu (voir la section *Overlay text is a
printf format* d'`AGENTS.md`). Code : `cvr_settings::hand_smoothing::scaled_rate` (4 tests).

---

## Déplacements et commandes

### Inverser saut et dash — `feature/swap-jump-dash`

**Option :** `xr_swap_jump_dash` (off par défaut).

Le jeu n'a pas d'association manette pour ces deux actions en VR (c'est le port qui les fabrique), donc le menu
*Key Bindings* du jeu ne peut pas les échanger. Activée, à pied :

- **stick droit poussé en butée vers le haut = saut**, tenu tant que le stick reste en butée (saut maintenu, seconde
  poussée pour le double saut) ;
- **A = dash**, au moment de l'appui.

Là où le dash est désactivé (voiture, menu, scanner, eau, écran d'appareil, caméra), avec une popup ouverte (le
téléphone prend A) et sur une échelle, A et le stick gardent leur rôle normal. Les invites à l'écran montrent les
commandes échangées. Code : `cvr_settings::jump_dash`, `cvr-rig` `xinput.rs`, `cvr-input` `prompts::chord_part`.

### Le sprint survit au saut — `feature/sprint-after-jump`

**Correctif, pas d'option.** Pour qui sprinte au clic L3 (`xr_sprint_mode` 1).

Avant, chaque saut coupait le sprint jusqu'au clic suivant. Cause trouvée dans les scripts du jeu 2.5
(`locomotionTransitions`) : `SprintEvents.OnEnter` pose `sprintInputLock` tant que `ToggleSprint` est maintenu, et
seule une mise à jour avec `ToggleSprint` à 0 le lève ; L3 tenu pendant le saut gardait donc le verrou.

Maintenant L3 est relâché pendant tout le saut ; à l'atterrissage, le jeu reprend le sprint de lui-même et le port
relance un appui neuf avec un nouveau délai d'abandon. Le geste de sprint est déplacé dans `cvr_input::sprint`
(testé). Confirmé en jeu.

### Clic L3 rapide = sprint avec une arme à deux mains — `feature/sprint-two-hand-l3`

**Correctif, pas d'option.** Contient aussi le correctif `cyberware-chord-support-grip` ci-dessous (mêmes lignes).

En prise à deux mains, la main de soutien tient toujours le grip gauche, donc chaque clic L3 lançait l'accord
cyberware (L3 + grip gauche, `cvr-rig` `cyberware_chord.rs`), qui s'emparait du clic : pas de sprint possible arme en
main. Maintenant, tant que `CyberpunkVR_TwoHandActive`, l'accord ne prend le clic qu'une fois déclenché (maintenu une
demi-seconde) ; un clic plus court reste le sprint. Sans prise à deux mains, rien ne change.

Limite connue (déjà présente avant) : grip gardé serré en continu, l'accord ne se déclenche qu'une fois par prise.

### La main de soutien garde l'arme pendant l'accord cyberware — `feature/cyberware-chord-support-grip`

**Correctif, pas d'option.**

L'accord cyberware (clic du stick gauche avec le grip gauche serré) mettait le grip gauche à zéro dès qu'il prenait
le clic ; la prise à deux mains lit ce grip, donc enfoncer le stick en tenant un fusil à deux mains faisait lâcher le
garde-main. En prise à deux mains, le grip est désormais laissé tel quel.

---

## Fichiers propres au fork sur `main`

- `AGENTS.md` réécrit pour les agents de code : carte du dépôt, build, tests, déploiement, sources de lissage des mains,
  règle des `%` dans le texte de l'overlay, lecture d'un crash du jeu, workflow des branches du fork.
- `FORK_FEATURES.md` : ce fichier.
