<p align="center"><img src="docs/icons/icon.png" width="96" alt="Logo de Desktop Companions : un chat pixel orange allongé sur un écran"></p>

<h1 align="center">Desktop Companions</h1>

<p align="center"><b>De petits animaux en pixels pour Windows qui vivent sur votre barre des tâches et sur le bord supérieur de vos fenêtres.</b><br>
Écrit en Rust. Deux petits exe, pas de runtime, pas de compte, rien à configurer.</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2011%20x64-e8833a" alt="Windows 11 x64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Desktop%20Companions%20License%201.0-e8833a" alt="Licence : Desktop Companions License 1.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <b>Français</b> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a></p>

<p align="center"><img src="docs/screenshots/hero.png" alt="Huit animaux pixel avec des accessoires sur un fond uni : un canard avec un haut-de-forme, un pingouin avec un chapeau de fête et des lunettes, une grenouille avec une couronne, un chat avec des lunettes de soleil, Claude et un crabe avec une casquette marchent sur la barre des tâches, un alien avec une auréole et un slime avec un chapeau de magicien se tiennent sur une fenêtre sombre"></p>

<div align="center">

### Téléchargement

**[DesktopCompanions-Setup.exe de la dernière version](https://github.com/MinecollYT/desktop-companions/releases/latest)** · Windows 11 x64 · installation par utilisateur, pas de droits administrateur

</div>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2,5 Mo</h3>de mémoire privée<br><sub>un compagnon qui se promène</sub></td>
    <td align="center" width="25%"><h3>~0,5 %</h3>d’un cœur de CPU<br><sub>un compagnon qui marche, 3,7 % pour 50</sub></td>
    <td align="center" width="25%"><h3>1</h3>thread<br><sub>pas de GPU, pas de framework d’interface dans le processus des animaux</sub></td>
    <td align="center" width="25%"><h3>0</h3>compte ni suivi<br><sub>la config et la sauvegarde restent sur votre PC</sub></td>
  </tr>
</table>

## Pourquoi Desktop Companions

- **Ils utilisent le bureau que vous avez déjà.** Les animaux marchent sur la barre des tâches et
  sur le bord supérieur des fenêtres ouvertes, grimpent sur les côtés, se suspendent au plafond et
  tombent quand vous déplacez une fenêtre.
- **Ils restent petits.** Un compagnon utilise environ 2,5 Mo de mémoire privée et un demi pour
  cent d’un cœur quand il marche. Quand rien ne bouge, rien n’est dessiné. Les chiffres sont dans
  [Performances](#performances).
- **Ils ne regardent pas ce que vous tapez.** Pour réagir à la frappe, le programme demande
  seulement à Windows l’heure de la dernière saisie. Il n’y a pas de hook clavier. Voir
  [Confidentialité](#confidentialité).
- **Vous pouvez tout désactiver.** Chaque comportement a son propre interrupteur dans les
  paramètres, des empreintes au vol du curseur.

## Fonctionnalités

<p align="center"><img src="docs/animations/walk.gif" alt="Animation : canard, chat, crabe, grenouille, pingouin, slime, alien et Claude marchent de gauche à droite sur une barre sombre"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/window-edge.png" alt="Un alien avec une auréole et un slime avec un chapeau de magicien se tiennent sur le bord supérieur d’une fenêtre sombre, avec des empreintes et une traînée de bave derrière eux"><br><b>Bords de fenêtre</b><br>Chaque bord supérieur visible d’une fenêtre sert de sol. Les parties cachées d’une fenêtre sont ignorées.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/accessories.png" alt="Un chat avec des lunettes de soleil et une écharpe, un crabe avec une casquette bleue et Claude avec des lunettes pixel sur la barre des tâches, de petits cœurs au-dessus du crabe et de Claude"><br><b>Accessoires</b><br>16 chapeaux, lunettes et plus. Chacun convient à tous les animaux et a sa propre vue de face, de côté et de dos.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/footprints.png" alt="Un canard marche vers la gauche sur la barre des tâches, un pingouin avec un chapeau de fête se tient près d’une balle rouge, des empreintes grises le long du bord derrière eux"><br><b>Empreintes</b><br>Chaque animal laisse ses propres traces et particules. Elles s’effacent après quelques secondes.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/context-menu.png" alt="Menu du clic droit d’un compagnon : Caresser, Nourrir, Accessoires, Démarrer le mode concentration, Réactiver le son, Retirer ce compagnon, Paramètres, Quitter"><br><b>Menu du clic droit</b><br>Caresser, nourrir, habiller ou retirer un seul compagnon.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-pets.png" alt="Fenêtre de paramètres en style rétro 8 bits, onglet Animaux : huit cartes d’animaux et un nombre de 1 à 5 par animal"><br><b>Choisissez votre bande</b><br>Choisissez les animaux et combien de chaque.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-wardrobe.png" alt="Paramètres, onglet Garde-robe pour le canard : 16 accessoires avec des bordures colorées selon la rareté, haut-de-forme et nœud papillon marqués comme portés, monocle, sac à dos et aura arc-en-ciel verrouillés"><br><b>Garde-robe</b><br>Habillez chaque compagnon. La couleur de la bordure indique la rareté, les objets verrouillés viennent des cadeaux.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-behavior.png" alt="Paramètres, onglet Comportement : interrupteurs activé et désactivé pour le mouvement, l’humeur, la souris et le chaos"><br><b>Comportement</b><br>Un interrupteur par comportement : mouvement, humeur, souris et chaos.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/animals.png" alt="Les huit animaux en rangée, vus de face, une fois sans rien et une fois avec un haut-de-forme et des lunettes"><br><b>Neuf animaux</b><br>Alien, canard, crabe, Claude, chat, Garfield, grenouille, pingouin et slime, pixel art 32x32 dessiné pour ce projet.</td>
  </tr>
</table>

## Toutes les fonctionnalités

**Animaux**

- Neuf animaux : alien, canard, crabe, Claude, chat, Garfield (un chat tigré roux bien rond, inspiré
  d’un vrai chat), grenouille, pingouin et slime. Pixel art 32x32 original, mis à l’échelle par
  paliers entiers pour que les pixels restent nets. 17 animations chacun, vue de face, de côté et
  de dos.
- Variantes de couleur : six par animal (sept pour le chat ; Garfield n’a qu’un seul look fixe), une au hasard pour chaque nouveau
  compagnon, modifiable par compagnon dans la Garde-robe. Chaque compagnon a aussi une teinte
  légèrement différente (désactivable).
- Jusqu’à 100 compagnons à la fois, dans n’importe quel mélange. Ils se remarquent et se retrouvent.
- La taille se règle dans les paramètres.

**Mouvement** (chacun peut être désactivé)

- Marcher sur la barre des tâches et sur le bord supérieur des fenêtres, s’y asseoir et y dormir.
- Grimper sur les bords des fenêtres et de l’écran, marcher au plafond.
- Gravité : un compagnon tombe quand sa fenêtre est déplacée, réduite ou fermée, et après que vous
  l’avez lancé.
- Plusieurs écrans, y compris avec des DPI différents, des coordonnées négatives et des écrans
  branchés ou débranchés.
- Se cache pendant qu’un jeu ou une vidéo tourne en plein écran.
- Sautent sur les bords de fenêtre à leur portée. Le chat, la grenouille et l'alien sautent le
  mieux, Garfield rarement, le canard et le pingouin ne volettent que sur des bords bas. Le slime
  grimpe sur tous les bords de l'écran et traverse le plafond la tête en bas ; le chat et le crabe
  grimpent sur les côtés des fenêtres, le canard et le pingouin jamais.

**Comportement** (chacun peut être désactivé)

- Réagit quand vous tapez et s’endort quand vous êtes parti.
- S’occupe tout seul : joue, joue avec des jouets, ou s’assoit sur un bord, dos tourné, et regarde
  l’écran.
- Poursuit le curseur de la souris.
- Boude quand vous lui prenez son jouet.
- Personnalités : chaque animal a son tempérament. Les chats volent le curseur et dorment beaucoup,
  Garfield dort et mange le plus, le canard suit les autres, le pingouin fait des câlins, Claude lit
  beaucoup et ne vole jamais le curseur, le slime reste collé aux murs. Désactivé, tous se
  comportent pareil.
- Siestes de temps en temps, pas seulement en ton absence. Les chats le plus, Garfield plus que
  tous. Un clic les réveille.
- Actions propres : les chats font leur toilette, pétrissent et poussent la déco des bords de
  fenêtre, Garfield se couche dans un carton et se roule sur le dos, le canard marche en file et
  barbote dans une flaque, le pingouin glisse sur le ventre, la grenouille sautille et attrape des
  mouches, le crabe s'enterre et porte un coquillage, l'alien se téléporte et emporte des notes avec
  un rayon tracteur, Claude réfléchit, le slime goutte du plafond et mange les post-it.

**Souris** (chacun peut être désactivé)

- Cliquez sur un compagnon pour le caresser. Passer simplement la souris dessus ne fait rien.
- Nourrissez-le depuis le menu du clic droit (la nourriture s’achète à la boutique).
- Prenez-le et lancez-le.
- Si vous cliquez trop souvent, il s’énerve (3 clics en 2 s), puis il mord (5 clics en 2 s,
  réglable). Il peut aussi vous voler le curseur un instant.
- Menu du clic droit sur chaque compagnon.

**Chaos** (chacun peut être désactivé)

- Empreintes et particules qui s’effacent, différentes pour chaque animal.
- Apporte sur le bureau des images d’un dossier de votre choix.
- Apporte des notes adhésives avec des phrases ; vous pouvez écrire les vôtres.
- Traîne un peu les autres fenêtres. Désactivé par défaut.
- Claude apporte de faux messages d'erreur inoffensifs dans son propre style pixel. Un clic les ferme.

**Collection**

- Un cadeau sur minuteur (toutes les 60 minutes par défaut) avec six raretés, de Commun à Exotique.
- Les doublons se changent en pièces. Les pièces achètent de la nourriture, des jouets et de la
  décoration à la boutique. Tout reste en local et ne peut pas être échangé.
- 16 accessoires, nourriture, jouets et décoration comme une boule à neige, une plante et une lampe
  à lave avec lesquels les compagnons jouent.
- 15 succès locaux.

**Son et concentration**

- Sons par animal, volume et sourdine.
- Mode concentration avec minuteur : les compagnons restent tranquilles, pas de farces, pas de sons,
  pas de poursuite du curseur.
- Alarmes et rappels répétés.

**Contrôle**

- Icône de la zone de notification avec menu, démarrage avec Windows (facultatif), maintenir Échap
  pour quitter.
- Allemand et anglais, au choix, tous les textes dans des fichiers.
- Mods : vos propres animaux, accessoires, objets, succès et textes. Voir [Mods](#mods).
- Mise à jour automatique signée (désactivable). Voir [Confidentialité](#confidentialité).

## Commandes

| Action | Ce qui se passe |
|---|---|
| Clic gauche sur un compagnon | Le caresser. Plusieurs clics rapides l’énervent. |
| Faire glisser un compagnon | Le prendre. Le relâcher en mouvement le lance. |
| Clic droit sur un compagnon | Menu : caresser, nourrir, accessoires, mode concentration, sourdine, retirer ce compagnon, paramètres, quitter |
| Clic droit sur l’icône de la zone de notification | Menu : ajouter un compagnon, retirer un compagnon, pause, mode concentration, sourdine, paramètres, quitter |
| Double-clic sur l’icône de la zone de notification | Ouvrir les paramètres |
| Maintenir Échap (2 s par défaut) | Quitter. La durée est réglable ou peut être mise à 0 pour désactiver. |

## Paramètres

`companions-settings.exe` s’ouvre depuis le menu de la zone de notification. C’est un processus
séparé : il n’utilise de la mémoire que tant que la fenêtre est ouverte. Chaque modification est
enregistrée aussitôt et les compagnons la prennent en compte sans redémarrage.

| Onglet | Contenu |
|---|---|
| Animaux | Animaux et nombre de chaque, taille, légère variation de couleur par compagnon |
| Garde-robe | Couleur et accessoires par compagnon, boutique de nourriture, jouets et décoration |
| Comportement | Interrupteurs de mouvement, humeur, souris et chaos, dossier d’images, textes personnalisés des notes adhésives |
| Concentration | Minuteur de concentration, alarmes, rappels |
| Son | Sons des animaux, volume |
| Système | Démarrer avec Windows, masquer en plein écran, tous les écrans, durée d’Échap, dossier des mods |
| Succès | Progression |

Tous les fichiers sont dans `%APPDATA%\DesktopCompanions` :

| Fichier | Contenu |
|---|---|
| `config.toml` | Paramètres |
| `save.toml` | Pièces, objets, succès, statistiques |
| `mods\` | Mods |
| `memes\` | Dossier d’images par défaut |

Définissez la variable d’environnement `DESKTOP_COMPANIONS_DIR` pour utiliser un autre dossier, par
exemple pour une installation portable.

## Mods

Les mods sont autorisés. Ils sont chargés depuis le dossier des mods et ne modifient pas le
programme lui-même.

Un mod est un dossier dans `%APPDATA%\DesktopCompanions\mods\` avec un fichier `mod.toml`. Il
utilise le même format que les définitions intégrées dans [crates/core/builtin/builtin.toml](crates/core/builtin/builtin.toml) :

- `[[animal]]` : une feuille de sprites (PNG, images de 32x32, une ligne par animation), points
  d’ancrage pour les accessoires, les sons et les empreintes.
- `[[animal.variant]]` : variantes de couleur d’un animal, une table couleur source vers couleur
  cible pour la feuille de sprites, les empreintes et les particules. Les noms vont dans
  `lang/*.toml` sous `variant.<animal>.<id>`.
- `[[item]]` : accessoires (emplacement tête, yeux, cou ou corps), nourriture, jouets et
  décoration, avec rareté et prix.
- `[[achievement]]` : une statistique et un seuil.
- `[animal.traits]` : tempérament et capacités d'un animal (poids, durée des siestes, hauteur de
  saut, escalade, actions propres). Les valeurs hors limites sont bornées.
- `lang/en.toml` et `lang/de.toml` : noms et textes. Une liste `notes = [ ... ]` ajoute vos
  propres notes adhésives. Le bouton Textes de l’onglet Comportement crée ce fichier pour vous.

Une entrée avec le même ID qu’une entrée intégrée la remplace. Les chemins dans un mod sont
relatifs au dossier du mod. Les fichiers de mod cassés sont ignorés ; le reste se charge quand même.

## Confidentialité

Desktop Companions n’a ni compte, ni télémétrie, ni publicité. La config, la sauvegarde et les mods
restent dans le dossier de l’application sur votre PC.

**Recherche de mises à jour :** l’application demande à GitHub s’il existe une version plus
récente. C’est la seule connexion réseau qu’elle établit.

- **Quand :** 60 s après le démarrage, puis toutes les 24 h.
- **Où :** `api.github.com` pour la vérification. Quand vous installez une mise à jour, le
  téléchargement vient aussi de `github.com` et du serveur de téléchargement de GitHub
  (`*.githubusercontent.com`).
- **Ce qui est envoyé :** uniquement le User-Agent `desktop-companions/<version>`. Aucune donnée
  utilisateur, aucun identifiant, aucun réglage, aucune télémétrie. GitHub voit votre adresse IP
  comme pour toute requête web, voir la [déclaration de confidentialité de GitHub](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).
- **Signée :** chaque mise à jour est signée avec ed25519 et vérifiée avant l’installation :
  signature, SHA-256 et une version plus élevée que celle installée.
- **Désactiver :** Settings > System > Updates > « Check for updates » sur off. L’application
  n’établit alors plus aucune connexion réseau d’elle-même ; seul le bouton « Check now » interroge
  encore GitHub quand vous cliquez dessus.
- **Journal :** le dernier résultat est enregistré localement dans `%LOCALAPPDATA%\DesktopCompanions\update.log`.

Ce que le programme lit et fait, vérifié dans le code :

- **Frappe :** uniquement `GetLastInputInfo`, qui donne l’heure de la dernière saisie clavier ou
  souris, pas la touche. Il n’y a pas de hook clavier et rien n’est enregistré.
- **Échap pour quitter :** `GetAsyncKeyState` interroge uniquement la touche Échap.
- **Souris :** la position du curseur est lue pour caresser, faire glisser et poursuivre. Le vol du
  curseur le déplace avec `SetCursorPos`.
- **Fenêtres :** position et taille des fenêtres visibles, pour savoir où les compagnons peuvent se
  tenir. Les titres des fenêtres ne sont pas lus. Seul « déplacer les fenêtres » bouge d’autres
  fenêtres, et c’est désactivé par défaut.
- **Images :** lues uniquement depuis le dossier que vous choisissez (ou le dossier `memes`).
- **Démarrer avec Windows :** écrit une valeur sous `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
  uniquement quand vous l’activez, et la supprime quand vous la désactivez.

## Performances

Build release, Windows 11, 2560x1440, 60 s par mesure, son coupé :

| | |
|---|---|
| 1 compagnon qui marche | **2,5 Mo** de mémoire privée, **0,49 %** d’un cœur, 1 thread |
| 1 compagnon immobile | **2,4 Mo**, **0,26 %** |
| 10 compagnons | **6,7 Mo**, **2,66 %** |
| 50 compagnons | **8,8 Mo**, **3,70 %** |
| 100 compagnons | **10,8 Mo**, **8,65 %** |
| Fenêtre des paramètres | ~54 Mo tant qu’elle est ouverte, **0** après fermeture (processus séparé) |
| `companions.exe` | **2,2 Mo**, sprites et sons intégrés |

Comment : les animaux sont des fenêtres en couches Win32 dessinées sur le CPU, sans contexte GPU ni
framework d’interface. Rien n’est redessiné tant que rien ne change, les changements de fenêtres
arrivent par des hooks d’événements au lieu d’un sondage, tous les déplacements de fenêtres d’une
image partent en un seul lot et les compagnons au repos ne sont mis à jour qu’à leur prochaine
image d’animation.

Tous les chiffres et la façon dont ils ont été mesurés : [docs/benchmarks.md](docs/benchmarks.md) (en anglais).

## Installation

Nécessite Windows 11 x64. Windows 10 x64 devrait fonctionner mais n’a pas été testé.

Téléchargez `DesktopCompanions-Setup-<version>.exe` depuis la page [Releases](https://github.com/MinecollYT/desktop-companions/releases) et lancez-le. Il
s’installe par utilisateur dans `%LOCALAPPDATA%\Programs\Desktop Companions`, sans droits
administrateur (le dossier peut être changé). Options : démarrer avec Windows, raccourci sur le
bureau. Les mises à jour s’installent toutes seules (voir [Confidentialité](#confidentialité)).

Pour le supprimer : Paramètres Windows > Applications > Applications installées > Desktop
Companions > Désinstaller. Vos paramètres et votre sauvegarde restent, sauf si vous confirmez leur
suppression.

L’installateur n’a pas encore de signature Authenticode, SmartScreen avertit donc au premier
téléchargement. Vérifiez plutôt la signature de la version comme décrit dans [docs/releasing.md](docs/releasing.md#verifying-a-download-yourself).

## État et limites connues

- Windows uniquement.
- Des valeurs comme la durée d’effacement des empreintes, la vitesse de marche ou les probabilités
  des cadeaux ne sont que dans `config.toml`, pas dans la fenêtre des paramètres.

## Compiler depuis les sources

Il vous faut Windows, la toolchain Rust stable et les MSVC Build Tools avec un SDK Windows.
Compiler pour votre usage personnel est permis. Transmettre des builds ou des versions modifiées
n’est pas permis (voir [Licence](#licence)).

```
cargo build --release
cargo test
```

Les exe se trouvent dans `target\release\`. Avec `DESKTOP_COMPANIONS_PROF=1`, le programme écrit
des mesures de temps par phase dans `prof.log`, dans le dossier de l’application.

## Crédits

Construit avec [GPUI](https://www.gpui.rs/) (fenêtre des paramètres), [windows-rs](https://github.com/microsoft/windows-rs),
[png](https://github.com/image-rs/image-png), [image](https://github.com/image-rs/image),
[serde](https://serde.rs/) et [toml](https://github.com/toml-rs/toml).

- Polices : [Pixelify Sans](https://github.com/eifetx/Pixelify-Sans) et
  [Silkscreen](https://github.com/googlefonts/silkscreen), SIL Open Font License 1.1
  ([crates/settings/assets/fonts](crates/settings/assets/fonts)).
- Sons : échantillons CC0 de [Kenney](https://kenney.nl/) et de [Freesound](https://freesound.org/),
  chaque source est listée dans [assets/sounds/CREDITS.md](assets/sounds/CREDITS.md).
- Animaux, accessoires et objets : dessinés pour ce projet.

## Licence

[Desktop Companions License 1.0](LICENSE), basée sur la PolyForm Strict License 1.0.0 mais pas une
licence PolyForm. Le texte anglais de [LICENSE](LICENSE) fait foi ; ceci n’en est qu’un résumé :

- **Autorisé :** l’utiliser à toutes fins, aussi au travail et en entreprise. Charger vos propres mods.
- **Non autorisé :** le vendre ou demander quoi que ce soit en échange, aussi dans des lots ou
  derrière un paywall. Le modifier ou créer des œuvres dérivées. Le transmettre sous quelque forme
  que ce soit, aussi gratuitement ou au sein d’une entreprise. Chacun le télécharge depuis cette
  page GitHub ; partager le lien est permis.

Les polices gardent leur SIL Open Font License 1.1 et les sons leur licence CC0.

## Avertissement sur l’IA

Desktop Companions est fait avec Claude mais testé par un humain normal :)
