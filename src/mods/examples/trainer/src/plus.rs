//! The second pass on Menyoo DX12's options: what the first pass left "later" or "impossible" and
//! that this build can do after all. Options are variants of [`crate::more::O`] (so favourites,
//! search and hotkeys see them); their definitions and behaviour live here, the catalogue pages
//! (places, mod shop, wardrobe, animations...) in their own modules.
//!
//! Game functions without a script command go through [`crate::raw`] (bytes checked first). A row
//! whose function or command is missing says "indisponible" and does nothing.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use yasmani::controls;
use yasmani::menu::{Event, Menu, Page, Row};
use yasmani::{Error, Game, Result, Vec3};

use crate::extras::{say, UNAVAILABLE};
use crate::more::{self, d, names, on, set_on, set_val, spec, val, Def, Show, K, O};
use crate::raw::{self, F};

// ---- Definitions ---------------------------------------------------------------------------------

/// `(f32)`: wave strength override, handler 0x03E91F70 (one float cell).
pub const WATER_OVERRIDE_SET_STRENGTH: u64 = 0x4D39_395F_74FB_E457;

pub fn def(o: O) -> Def {
    use O::*;
    let t = K::Tog;
    let a = K::Act;
    match o {
        PlayerScale => d("Échelle du joueur (minuscule..géant)", "Taille de ton personnage (affichage ; la collision garde sa taille).", K::Val(spec(20, 300, 10, 100, Show::Hundredth("x"))), &[]),
        ScaleBurst => d("Rafale minuscule / géant", "Ton personnage rétrécit puis grandit pendant quelques secondes.", a, &[]),
        BulletTimeScale => d("Vitesse du ralenti en visant", "La vitesse du temps quand tu vises (0,15 à 0,75).", K::Val(spec(15, 75, 5, 30, Show::Hundredth("x"))), &[]),
        Drunk => d("Mode ivre (titubant)", "Tu titubes, la vue tangue.", t, &[]),
        DrunkWarp => d("Saut d'ivrogne", "Un petit saut au hasard autour de toi.", a, &[]),
        WobblyVision => d("Vision vacillante (10 s)", "L'écran tangue pendant 10 secondes.", a, &[]),
        BirdFlight => d("Vol d'oiseau (maintenir Saut)", "En l'air, maintiens Saut pour monter et planer devant toi.", t, &[]),
        Grapple => d("Grappin / toile (maintenir G ou LB+RB)", "Vise un point et maintiens G (ou LB+RB) : tu es tiré vers lui.", t, &[]),
        SuperPunch => d("Super coup de poing", "Les coups de poing projettent les gens au loin.", t, &[]),
        ZeroGFloat => d("Flottement zéro-G (ragdoll)", "Ton personnage flotte comme en apesanteur.", t, &[]),
        PlayerLowGravity => d("Gravité du monde sur le joueur", "Tes sauts et tes chutes suivent la gravité du monde choisie.", t, &[]),
        SubWater => d("Eau et niveau de la mer", "Inonder la ville, vider l'océan.", K::Sub(more::P_WATER), &[]),
        SeaLevel => d("Niveau de la mer (m)", "Décalage du niveau de la mer, de -50 à +120 m (0 : normal).", K::Val(spec(-50, 120, 1, 0, Show::Int(" m"))), &[]),
        WaveStrength => d("État de la mer (vagues)", "0 : selon la météo ; 5 agitée, 8 tempête, 12 ouragan.", K::Val(spec(0, 12, 1, 0, Show::Int(""))), &[WATER_OVERRIDE_SET_STRENGTH]),
        SeaReset => d("Niveau normal de la mer (0 m)", "Remet l'eau à sa hauteur.", a, &[]),
        FloodAnkle => d("Inondation aux chevilles (+3 m)", "L'eau monte sur les routes basses de la côte.", a, &[]),
        FloodStreet => d("Rues inondées (+8 m)", "Le centre-ville et les plages sous l'eau.", a, &[]),
        FloodRoof => d("Inondation des toits (+25 m)", "Les immeubles et les ponts noyés.", a, &[]),
        FloodAtlantis => d("Atlantide (+60 m)", "Toute la ville sous l'océan.", a, &[]),
        DrainOcean => d("Vider l'océan (-50 m)", "Le fond de la mer à découvert.", a, &[]),
        SubGravity => d("Gravité du monde", "Lune, zéro-G, lourde...", K::Sub(more::P_GRAVITY), &[]),
        WorldGravity => d("Échelle de gravité du monde", "1,00 : Terre. S'applique aux véhicules (et au joueur avec l'option dédiée).", K::Val(spec(0, 300, 5, 100, Show::Hundredth("x"))), &[]),
        GravZero => d("Zéro-G (0,0)", "", a, &[]),
        GravMoon => d("Lune (2,45)", "Un quart de la gravité terrestre.", a, &[]),
        GravLow => d("Faible (5,0)", "", a, &[]),
        GravEarth => d("Terre (9,8)", "La gravité normale.", a, &[]),
        GravHeavy => d("Lourde (18,0)", "", a, &[]),
        GravGlue => d("Super-glu (29,4)", "Trois fois la gravité terrestre.", a, &[]),
        MoonBurst => d("Rafale de gravité lunaire (15 s)", "Gravité lunaire pendant 15 secondes.", a, &[]),
        SubVisuals => d("Visuels", "Distance d'affichage (LOD).", K::Sub(more::P_VISUALS), &[]),
        LodScale => d("Distance d'affichage (LOD)", "1,00 : normal ; jusqu'à 2,50 (les valeurs basses ont fait planter le jeu chez chiev-vi).", K::Val(spec(100, 250, 25, 100, Show::Hundredth("x"))), &[]),
        VehGravity => d("Gravité du véhicule (m/s²)", "9,8 : normal ; 0 : flotte ; 35 : collé au sol.", K::Val(spec(0, 350, 5, 98, Show::Tenth(""))), &[]),
        VehGravityReset => d("Remettre la gravité du véhicule", "Celle du monde.", a, &[]),
        Siren => d("Sirène", "Allume la sirène (véhicules d'urgence).", t, &[]),
        LightMult => d("Puissance des phares", "1,0 : normal ; jusqu'à 10.", K::Val(spec(5, 100, 5, 10, Show::Tenth("x"))), &[]),
        SubPlaces => d("Lieux (1 414 lieux nommés)", "Par région et catégorie, ou recherche. Entrée : y aller.", K::Sub(P_PLACES), &[]),
        PlaceWaypoint => d("Lieux : poser un repère au lieu d'y aller", "Choisir un lieu pose le repère de la carte dessus.", t, &[]),
        PeakJump => d("Saut du sommet (900 m)", "Te place 900 m plus haut.", a, &[]),
        SubBody => d("Corps et morphologie", "Graisse, muscle, 36 zones, taille, préréglages (Jason / Lucia).", K::Sub(crate::looks::P_BODY), &[]),
        SubWardrobe => d("Garde-robe pièce par pièce", "Chaque vêtement, coiffure, maquillage et tatouage du jeu, avec ses variantes.", K::Sub(crate::looks::P_WARD), &[]),
        SubWalk => d("Démarches", "Analyser, copier, choisir une démarche.", K::Sub(crate::looks::P_WALK), &[]),
        SubVoice => d("Voix et cris", "Cris, douleur, grognement d'animal.", K::Sub(more::P_VOICE), &[]),
        VoiceType => d("Type de cri (0..20)", "Gauche / droite puis Entrée : ton personnage crie.", K::Val(spec(0, 20, 1, 0, Show::Int(""))), &[PLAY_PAIN]),
        VoiceNow => d("Crier maintenant", "Le cri choisi ci-dessus.", a, &[PLAY_PAIN]),
        VoiceRandom => d("Cri au hasard", "", a, &[PLAY_PAIN]),
        AnimalWarn => d("Grogner / rugir (animal)", "En animal : un avertissement à la personne la plus proche.", a, &[TASK_COMBAT_ANIMAL_WARN]),
        SubGym => d("Salle de sport et forme", "Niveaux de poids, muscle, cardio et concentration (1..5).", K::Sub(more::P_GYM), &[]),
        GymRead => d("Lire les niveaux actuels", "Les niveaux de Jason ou de Lucia.", a, &[]),
        GymWeight => d("Niveau de poids (1..5)", "Gauche / droite puis Entrée pour écrire (la sauvegarde le garde).", K::Val(spec(1, 5, 1, 3, Show::Int(""))), &[]),
        GymMuscle => d("Niveau de muscle (1..5)", "", K::Val(spec(1, 5, 1, 3, Show::Int(""))), &[]),
        GymCardio => d("Niveau de cardio (1..5)", "", K::Val(spec(1, 5, 1, 3, Show::Int(""))), &[]),
        GymFocus => d("Niveau de concentration (1..5)", "", K::Val(spec(1, 5, 1, 3, Show::Int(""))), &[]),
        GymMax => d("Tout au maximum (niveau 5)", "Les quatre niveaux à 5.", a, &[]),
        VoiceAuto => d("Cris automatiques", "Un cri au hasard toutes les 8 secondes (un grognement en animal).", t, &[PLAY_PAIN]),
        AnimalAttack => d("Attaque d'animal sur la touche d'attaque", "En animal : la touche d'attaque charge la personne la plus proche.", t, &[TASK_COMBAT_ANIMAL_CHARGE_PED]),
        StripNearbyAuto => d("Déshabiller les PNJ (continu)", "Les gens autour (15 m) perdent leurs vêtements en permanence.", t, &[]),
        LockSkin => d("Garder ce personnage en permanence", "Si le jeu remet ton personnage (cinématique, mission), tu redeviens celui-ci.", t, &[]),
        RandomNearbyOutfits => d("Tenues aléatoires des PNJ proches", "Chaque personne à 30 m prend une tenue au hasard de son modèle.", a, &[]),
        ModelOutfitRandom => d("Tenue aléatoire du modèle (jeu)", "Une des tenues que le jeu prévoit pour ton modèle.", a, &[]),
        SubLsc => d("Atelier (mod shop)", "Chaque catégorie de pièces du véhicule : peinture, néons, roues, vitres, livrées, plaques, performances...", K::Sub(crate::lsc::P_LSC), &[]),
        InfiniteFuel => d("Carburant infini", "Le réservoir reste plein.", t, &[crate::lsc::SET_MIN_PETROL_FRACTION]),
        Refuel => d("Faire le plein", "", a, &[crate::lsc::SET_PETROL_FRACTION]),
        FuelBurn => d("Consommation de carburant", "100 % : normale ; 0 : aucune ; jusqu'à 300 %.", K::Val(spec(0, 300, 25, 100, Show::Int(" %"))), &[crate::lsc::PETROL_CAP_LEVEL, crate::lsc::SET_PETROL_FRACTION]),
        FuelShow => d("Niveau de carburant", "Le réservoir du véhicule.", a, &[crate::lsc::PETROL_CAP_LEVEL]),
        DriveOnWater => d("Rouler sur l'eau", "Le véhicule reste à la surface de l'eau.", t, &[GET_WATER_HEIGHT]),
        VehGlide => d("Planer (véhicule)", "En l'air, maintiens Saut / frein à main : la chute ralentit.", t, &[]),
        VehFly => d("Véhicule volant", "Accélère : le véhicule vole vers où regarde la caméra.", t, &[]),
        VehWeapons => d("Armes du véhicule (klaxon)", "Le klaxon tire une explosion devant le véhicule.", t, &[]),
        PaintGun => d("Pistolet à peinture", "Tirer sur un véhicule lui donne une peinture au hasard (articles du jeu).", t, &[crate::extras::n::IS_PED_SHOOTING]),
        RandomPaint => d("Peinture au hasard", "Une peinture du jeu au hasard pour chaque couche (principale, secondaire, nacrée).", a, &[]),
        VehWet => d("Brillance (humidité) de la carrosserie", "0 : sèche ; 1,0 : mouillée et brillante.", K::Val(spec(0, 10, 1, 0, Show::Tenth(""))), &[SET_VEHICLE_WET_LEVEL]),
        AutoTracker => d("Retirer les traceurs automatiquement", "Chaque véhicule où tu montes perd ses traceurs.", t, &[]),
        AutoFlip => d("Remise sur roues automatique", "Le véhicule se retourne seul s'il est sur le toit.", t, &[]),
        BulletproofInside => d("Pare-balles dans un véhicule", "Les balles ne te touchent plus quand tu es dans un véhicule.", t, &[]),
        VehDirt => d("Saleté / boue du véhicule", "0 : propre ; 15 : couvert de boue.", K::Val(spec(0, 15, 1, 0, Show::Int(""))), &[SET_VEHICLE_DIRT_LEVEL]),
        ExplodeLookedAt => d("Faire exploser le véhicule visé", "Le véhicule que tu regardes (200 m).", a, &[]),
        PilotStyle => d("Style de conduite", "Comment le pilote automatique conduit.", K::Val(names(0, DRIVE_STYLE_NAMES)), &[]),
        SubAnim => d("Animations et scénarios", "1 424 animations du jeu par groupe (danse, assis, sport...) ; sur toi ou les autres.", K::Sub(crate::act::P_ANIM), &[crate::act::n::TASK_START_SCENARIO_IN_PLACE_HASH]),
        AnimHandsLoop => d("Boucle scénario / mains en l'air", "", t, &[]),
        CarryNearest => d("Porter la personne la plus proche", "Sur l'épaule (encore : la poser). Marche aussi sur un corps.", a, &[crate::act::n::ATTACH_ENTITY_TO_ENTITY, crate::act::n::DETACH_ENTITY]),
        Restrain => d("Menotter le PNJ le plus proche", "", a, &[crate::act::n::CUFF_PED]),
        Unrestrain => d("Libérer le PNJ le plus proche", "", a, &[crate::act::n::UNCUFF_PED]),
        PetCompanion => d("Invoquer un chien de compagnie", "Un chien qui te suit et te défend.", a, &[]),
        ZombieHorde => d("Faire apparaître une horde (5)", "Cinq assaillants lents qui viennent vers toi.", a, &[]),
        ZombieMode => d("Apocalypse zombie", "Les gens autour se retournent contre toi, quelques-uns à la fois.", t, &[]),
        ClearHorde => d("Effacer la horde", "Supprime les assaillants créés.", a, &[]),
        WaveArena => d("Survie par vagues", "Des vagues d'ennemis de plus en plus nombreuses ; la suivante quand tout le monde est tombé.", t, &[]),
        WaveNext => d("Passer à la vague suivante", "", a, &[]),
        WaveRestart => d("Recommencer à la vague 1", "", a, &[]),
        WaveStatus => d("État de la survie", "Vague et ennemis restants.", a, &[]),
        NeverWear => d("L'arme ne s'use jamais", "L'arme en main reste neuve.", t, &[crate::act::n::WEAPON_NEVER_WEARS]),
        CleanWeapon => d("Nettoyer l'arme (rouille, suie, saleté)", "Remet les trois usures de l'arme en main à zéro.", a, &[crate::act::n::WEAPON_WEAR_A, crate::act::n::WEAPON_WEAR_B, crate::act::n::WEAPON_WEAR_C]),
        WearA => d("Usure de l'arme 1 (suie)", "Couche d'usure 1 de l'arme en main (ordre des couches non vérifié en jeu).", K::Val(spec(0, 10, 1, 0, Show::Tenth(""))), &[crate::act::n::WEAPON_WEAR_A]),
        WearB => d("Usure de l'arme 2 (saleté)", "Couche d'usure 2.", K::Val(spec(0, 10, 1, 0, Show::Tenth(""))), &[crate::act::n::WEAPON_WEAR_B]),
        WearC => d("Usure de l'arme 3 (rouille)", "Couche d'usure 3.", K::Val(spec(0, 10, 1, 0, Show::Tenth(""))), &[crate::act::n::WEAPON_WEAR_C]),
        RapidFire => d("Tir rapide", "En visant, maintiens le tir : des balles de l'arme en main à la cadence choisie.", t, &[crate::act::n::SHOOT_SINGLE_BULLET_BETWEEN_COORDS, crate::act::n::GET_PED_CURRENT_HELD_WEAPON]),
        RapidFireRate => d("Cadence du tir rapide", "Balles par seconde.", K::Val(spec(4, 25, 1, 12, Show::Int(" /s"))), &[]),
        Triggerbot => d("Tir automatique sur la cible visée", "Une personne dans le viseur reçoit une balle.", t, &[crate::act::n::SHOOT_SINGLE_BULLET_BETWEEN_COORDS, crate::act::n::GET_PED_CURRENT_HELD_WEAPON]),
        Tranquilizer => d("Balles tranquillisantes", "La personne touchée s'effondre.", t, &[crate::extras::n::IS_PED_SHOOTING]),
        SlingshotGun => d("Pistolet catapulte", "Ce que tu touches s'envole.", t, &[crate::extras::n::IS_PED_SHOOTING]),
        AttackerGun => d("Pistolet à assaillants", "Un assaillant apparaît là où tu tires.", t, &[crate::extras::n::IS_PED_SHOOTING]),
        BodyguardGun => d("Pistolet à gardes du corps", "Un garde du corps apparaît là où tu tires.", t, &[crate::extras::n::IS_PED_SHOOTING]),
        ExplosiveMelee => d("Coups explosifs", "Tes coups au corps à corps explosent.", t, &[]),
        BlackHole => d("Trou noir", "Aspire les gens et les véhicules vers le point visé.", t, &[]),
        OrbitalStrike => d("Frappe orbitale au viseur", "Une série d'explosions là où tu vises.", a, &[]),
        FireAtCrosshair => d("Feu au viseur (20 s)", "", a, &[]),
        PropAboveCrosshair => d("Objet au hasard au-dessus du viseur", "Un objet chargé autour tombe là où tu vises.", a, &[]),
        SubAttach => d("Attaches, échelle et cartes", "Attacher l'objet sélectionné à toi ou à ton véhicule, échelle, scènes sauvegardées.", K::Sub(more::P_ATTACH), &[crate::act::n::ATTACH_ENTITY_TO_ENTITY]),
        AttachX => d("Décalage X (côté)", "En dixièmes de mètre.", K::Val(spec(-50, 50, 1, 0, Show::Tenth(" m"))), &[]),
        AttachY => d("Décalage Y (devant)", "", K::Val(spec(-50, 50, 1, 0, Show::Tenth(" m"))), &[]),
        AttachZ => d("Décalage Z (hauteur)", "", K::Val(spec(-50, 50, 1, 0, Show::Tenth(" m"))), &[]),
        AttachPitch => d("Tangage de l'attache", "", K::Val(spec(-180, 180, 15, 0, Show::Int("°"))), &[]),
        AttachRoll => d("Roulis de l'attache", "", K::Val(spec(-180, 180, 15, 0, Show::Int("°"))), &[]),
        AttachYaw => d("Lacet de l'attache", "", K::Val(spec(-180, 180, 15, 0, Show::Int("°"))), &[]),
        AttachToMe => d("Attacher l'objet sélectionné à moi", "Avec les décalages ci-dessus.", a, &[crate::act::n::ATTACH_ENTITY_TO_ENTITY]),
        AttachToVeh => d("Attacher l'objet sélectionné à mon véhicule", "", a, &[crate::act::n::ATTACH_ENTITY_TO_ENTITY]),
        DetachSelected => d("Détacher l'objet sélectionné", "", a, &[crate::act::n::DETACH_ENTITY]),
        DetachAll => d("Détacher tous les objets placés", "", a, &[crate::act::n::DETACH_ENTITY]),
        AttachReset => d("Remettre les décalages à zéro", "", a, &[]),
        PresetCarryAhead => d("Préréglage : porté devant moi", "", a, &[crate::act::n::ATTACH_ENTITY_TO_ENTITY]),
        PresetHat => d("Préréglage : sur la tête", "", a, &[crate::act::n::ATTACH_ENTITY_TO_ENTITY]),
        PresetRoof => d("Préréglage : sur le toit du véhicule", "", a, &[crate::act::n::ATTACH_ENTITY_TO_ENTITY]),
        PresetBumper => d("Préréglage : rampe au pare-chocs", "", a, &[crate::act::n::ATTACH_ENTITY_TO_ENTITY]),
        SelectedScale => d("Échelle de l'objet sélectionné", "Tenue chaque image (affichage seulement).", t, &[]),
        SelectedScale2 => d("Valeur d'échelle", "", K::Val(spec(20, 500, 10, 100, Show::Hundredth("x"))), &[]),
        SubMaps => d("Cartes et scènes sauvegardées", "Sauvegarder tous les objets placés, les replacer plus tard.", K::Sub(crate::act::P_MAPS), &[]),
        SubWeaponGroups => d("Armes par catégorie", "Pistolets, fusils, fusils à pompe, lourdes, mêlée... (groupes du jeu).", K::Sub(crate::act::P_WGROUPS), &[]),
        SaveLoadout => d("Sauvegarder mes armes", "Le jeu d'armes que tu portes.", a, &[]),
        EquipLoadout => d("Remettre les armes sauvegardées", "", a, &[]),
        RandomWeaponShot => d("Arme au hasard à chaque tir", "", t, &[crate::extras::n::IS_PED_SHOOTING]),
        ArmNearbyHeld => d("Donner mon arme aux PNJ proches", "L'arme que tu tiens, à chaque personne à 20 m.", a, &[crate::act::n::GET_PED_CURRENT_HELD_WEAPON]),
        TowAimed => d("Remorquer le véhicule visé", "Vise un véhicule depuis le tien : il est accroché derrière toi.", a, &[crate::act::n::ATTACH_ENTITY_TO_ENTITY]),
        TowRelease => d("Lâcher le véhicule remorqué", "", a, &[crate::act::n::DETACH_ENTITY]),
        SpoonAddVehicle => d("Ajouter mon véhicule à l'éditeur", "Le véhicule actuel (ou le dernier créé) devient un objet de l'éditeur.", a, &[]),
        SpoonGrab => d("Prendre l'objet du monde le plus proche", "L'objet le plus proche devient sélectionnable dans l'éditeur.", a, &[]),
        SpoonBring => d("Amener l'objet sélectionné ici", "Devant toi.", a, &[]),
        SpoonClone => d("Cloner l'objet sélectionné", "Le même modèle, 2 m à côté.", a, &[]),
        SpoonCollision => d("Collision de l'objet sélectionné", "", t, &[crate::extras::n::SET_ENTITY_COLLISION]),
        SubTheme => d("Thème du menu", "Couleurs, position, taille, titre, police, lignes affichées.", K::Sub(more::P_THEME), &[]),
        ThemePreset => d("Thème", "Gauche / droite : 19 thèmes (Classique cyan, Rouge sang, Cyberpunk...).", K::Val(names(0, crate::theme::PRESET_NAMES)), &[]),
        MenuX => d("Position horizontale", "Pixels depuis la gauche (écran 1920).", K::Val(spec(0, 1500, 20, 126, Show::Int(" px"))), &[]),
        MenuY => d("Position verticale", "Pixels depuis le haut (écran 1080).", K::Val(spec(0, 700, 20, 123, Show::Int(" px"))), &[]),
        MenuScale => d("Taille du menu", "1,00 : taille d'origine.", K::Val(spec(60, 220, 5, 100, Show::Hundredth("x"))), &[]),
        PanelAlpha => d("Opacité du fond", "", K::Val(spec(30, 100, 2, 96, Show::Int(" %"))), &[]),
        ColAccent => d("Couleur d'accent", "", K::Val(names(0, crate::theme::COL_NAMES)), &[]),
        ColAccent2 => d("Couleur d'accent 2", "", K::Val(names(0, crate::theme::COL_NAMES)), &[]),
        ColBanner => d("Couleur du bandeau", "", K::Val(names(0, crate::theme::COL_NAMES)), &[]),
        ColPanel => d("Couleur du fond", "", K::Val(names(0, crate::theme::COL_NAMES)), &[]),
        ColHighlight => d("Couleur de la sélection", "", K::Val(names(0, crate::theme::COL_NAMES)), &[]),
        ColText => d("Couleur du texte", "", K::Val(names(0, crate::theme::COL_NAMES)), &[]),
        ShowDescription => d("Barre de description", "", t, &[]),
        ShowFooter => d("Pied de menu (nom et position)", "", t, &[]),
        ShowCounter => d("Compteur d'options", "", t, &[]),
        ShowLogo => d("Logo du bandeau", "", t, &[]),
        BannerGradient => d("Dégradé du bandeau", "", t, &[]),
        CenterOptions => d("Options centrées", "", t, &[]),
        BoldOptions => d("Police grasse pour les options", "", t, &[]),
        ThemeAccentBar => d("Logo aux couleurs du thème", "", t, &[]),
        KeyHints => d("Aide des touches (bas à droite)", "Retour, Valider, Épingler, Page.", t, &[]),
        MenuTitle => d("Titre du menu", "Tape le nom affiché dans le bandeau.", a, &[]),
        MenuSnap => d("Remettre le menu en haut à gauche", "", a, &[]),
        ThemeSave => d("Sauvegarder ce thème", "", a, &[]),
        SubThemes => d("Thèmes sauvegardés", "", K::Sub(crate::theme::P_THEMES), &[]),
        ThemeReset => d("Thème d'origine", "Remet le look Yasmani.", a, &[]),
        Crosshair => d("Réticule", "Dessiné au centre de l'écran, menu fermé.", K::Val(names(0, &["Aucun", "Point", "Croix", "Tactique", "Cercle"])), &[]),
        CrossColour => d("Couleur du réticule", "", K::Val(names(14, crate::theme::PALETTE_NAMES)), &[]),
        Letterbox => d("Bandes cinéma", "Bandes noires en haut et en bas.", t, &[]),
        LetterboxSize => d("Hauteur des bandes", "", K::Val(spec(40, 240, 10, 130, Show::Int(" px"))), &[]),
        TelemetryBar => d("Barre de télémétrie", "FPS, position et heure en haut de l'écran.", t, &[]),
        AnalogClock => d("Horloge à aiguilles", "L'heure du jeu en haut à droite.", t, &[]),
        CamRoll => d("Roulis de la caméra libre (inclinaison)", "", K::Val(spec(-45, 45, 5, 0, Show::Int("°"))), &[]),
        DollyAdd => d("Travelling : ajouter un point (vue actuelle)", "", a, &[]),
        DollyPlay => d("Travelling : lire le chemin", "La caméra glisse d'un point à l'autre.", a, &[]),
        DollyStop => d("Travelling : arrêter", "", a, &[]),
        DollyClear => d("Travelling : effacer les points", "", a, &[]),
        DollyLoop => d("Travelling : en boucle", "", t, &[]),
        DollySeconds => d("Travelling : durée d'un segment", "", K::Val(spec(1, 15, 1, 4, Show::Int(" s"))), &[]),
        DollyStatus => d("Travelling : état", "", a, &[]),
        SkyColour => d("Couleur du ciel (expérimental)", "Réécrit les teintes du ciel à chaque image.", t, &[]),
        SkyColourPick => d("Teinte du ciel", "", K::Val(names(3, crate::theme::PALETTE_NAMES)), &[]),
        TestSound => d("Tester les sons du menu", "Joue le son « valider » du jeu.", a, &[]),
        SubChaos => d("Chaos et arc-en-ciel", "Événements au hasard, véhicules et trafic arc-en-ciel, tenues au hasard.", K::Sub(more::P_CHAOS), &[]),
        RainbowPaint => d("Véhicule arc-en-ciel", "La teinte de ton véhicule change sans arrêt.", t, &[]),
        RainbowTraffic => d("Trafic arc-en-ciel", "Les véhicules autour changent de teinte.", t, &[]),
        RainbowPeds => d("Tenues au hasard autour (continu)", "", t, &[]),
        ChaosMode => d("Mode chaos (événements chronométrés)", "Explosions, météo, bagarres, ralentis, véhicules surprises...", t, &[]),
        ChaosSeconds => d("Intervalle du chaos", "", K::Val(spec(5, 120, 5, 20, Show::Int(" s"))), &[]),
        ChaosEvent => d("Déclencher un événement au hasard", "", a, &[]),
        ChaosVehicle => d("Véhicule surprise dans la rue", "", a, &[]),
        CopyModel => d("Copier le hash de mon modèle", "Dans le presse-papiers Windows.", a, &[]),
        CopyLastVehicle => d("Copier le hash du dernier véhicule créé", "", a, &[]),
        CopyLastProp => d("Copier le hash de l'objet sélectionné (éditeur)", "", a, &[]),
        CopyPos => d("Copier ma position", "x, y, z", a, &[]),
        CopyWorn => d("Copier mes pièces portées", "Liste des articles (hash).", a, &[]),
        PortalA => d("Poser le portail A ici", "Marcher sur un portail mène à l'autre.", a, &[]),
        PortalB => d("Poser le portail B ici", "", a, &[]),
        PortalClear => d("Effacer les portails", "", a, &[]),
        TpToFreecam => d("Aller à la caméra libre", "Là où regarde la caméra.", a, &[]),
        TpToSelected => d("Aller à l'objet sélectionné (éditeur)", "", a, &[]),
        TpDeepOcean => d("Aller en pleine mer", "", a, &[]),
        TpNearestPlace => d("Aller au lieu nommé le plus proche", "", a, &[]),
        WaypointXY => d("Poser le repère en X, Y", "Tape « x, y ».", a, &[]),
        TpLeft => d("À gauche", "Du pas de téléportation.", a, &[]),
        TpRight => d("À droite", "", a, &[]),
        GeoFence => d("Alerte de zone (géobarrière)", "Prévient quand tu t'éloignes de l'endroit où tu l'as activée.", t, &[]),
        GeoFenceRadius => d("Rayon de la zone", "", K::Val(spec(50, 2000, 50, 300, Show::Int(" m"))), &[]),
        RandomTime => d("Heure au hasard", "", a, &[]),
        SubMacros => d("Scripts et macros", "Enchaîner des options du menu, des attentes, des téléportations.", K::Sub(crate::misc::P_MACROS), &[]),
        IgniteSelf => d("S'enflammer (rafale de flammes)", "Ton personnage prend feu (avec l'immunité au feu, sans danger).", a, &[crate::act::START_ENTITY_FIRE]),
        IgniteVehicle => d("Enflammer le moteur", "Le véhicule prend feu.", a, &[crate::act::START_ENTITY_FIRE]),
        IgniteNearby => d("Enflammer les PNJ proches", "Les personnes à 15 m (sauf tes gardes du corps).", a, &[crate::act::START_ENTITY_FIRE]),
        FreezeVeh => d("Figer le véhicule", "Le véhicule reste en place.", t, &[crate::extras::n::FREEZE_ENTITY_POSITION]),
        KeepEngineOn => d("Garder le moteur allumé en sortant", "", t, &[]),
        ClearSpawned => d("Effacer tout ce que le menu a créé", "Horde, assaillants, dernier véhicule.", a, &[]),
        BreatheFire => d("Cracher du feu (maintenir F)", "Des flammes devant toi.", t, &[]),
        SubClasses => d("Véhicules par catégorie", "Les catégories du jeu : supercars, motos, bateaux, avions...", K::Sub(crate::lsc::P_CLASSES), &[]),
        SubSavedVeh => d("Véhicules sauvegardés", "Sauvegarde le véhicule actuel avec ses pièces ; refais-le apparaître.", K::Sub(crate::lsc::P_SAVED_VEH), &[]),
        _ => d("?", "", a, &[]),
    }
}

/// `(vehicle, f32 0..15)`.
pub const SET_VEHICLE_DIRT_LEVEL: u64 = 0x116E_A2F5_8A73_CB9F;
const DRIVE_STYLE_NAMES: &[&str] = &["Normal (jeu)", "Évite le trafic", "Pressé", "Ignore les feux", "Agressif"];
const DRIVE_STYLES: [u32; 5] = [0x0010_4083, 0x000C_0024, 0x400C_0025, 0x002C_0025, 0x000C_023C];

/// The autopilot's driving style (the game's flag sets).
pub fn driving_style() -> yasmani::DrivingStyle {
    yasmani::DrivingStyle(DRIVE_STYLES[(val(O::PilotStyle) as usize).min(4)])
}

/// `(vector3 at, f32* height) -> bool`: handler 0x04A879A0.
pub const GET_WATER_HEIGHT: u64 = 0xD77E_C096_0357_4DC0;
/// `(vehicle, f32)`: handler 0x04A94E90.
pub const SET_VEHICLE_WET_LEVEL: u64 = 0x9042_E078_A554_4F60;

/// `(ped, i32 type, f32, bool)`: handler 0x04BF2E40 reads cells 2, 3 (+0x18) and 4 (+0x20).
pub const PLAY_PAIN: u64 = 0xFC75_A313_4365_1E99;
/// `(animal, target, any, bool)`.
pub const TASK_COMBAT_ANIMAL_CHARGE_PED: u64 = 0x3066_0C97_11C5_5BEB;
/// `(animal, target, i32 ms)`.
pub const TASK_COMBAT_ANIMAL_WARN: u64 = 0x8499_F169_069F_0C2A;

/// Gym levels: stat "current level" of each fitness track, scoped by character (chiev-vi, from Menyoo
/// DX12 v3.1.0's MIT rvas.json): weight, muscle, cardio, focus.
const STAT_CURRENT_LEVEL: u32 = 0x29BF_0DEE;
const GYM_TRACKS: [u32; 4] = [0x9C0E_774C, 0xBA36_579A, 0x151F_A137, 0xE391_E9E5];
const SCOPE_JASON: u32 = 0x2535_0E5C; // joaat("charjason")
const SCOPE_LUCIA: u32 = 0xB363_4B85; // joaat("charlucia")

fn gym_scope(g: &Game<'_>) -> Result<u32> {
    let h = me_h(g)?;
    match raw::protagonist(g, h) {
        Some(true) => Ok(SCOPE_LUCIA),
        Some(false) => Ok(SCOPE_JASON),
        None => Err(Error::Refused("joue Jason ou Lucia")),
    }
}

fn gym_write(g: &Game<'_>, k: usize, v: i32) -> Result<()> {
    let scope = gym_scope(g)?;
    if raw::stat_set(STAT_CURRENT_LEVEL, GYM_TRACKS[k], scope, v.clamp(1, 5)) {
        Ok(())
    } else {
        Err(Error::Refused("le jeu n'accepte pas d'écriture de stat maintenant"))
    }
}

/// Whether the game functions an option needs are there (the native ones are checked by `more`).
pub fn ready(g: &Game<'_>, o: O) -> bool {
    use O::*;
    let _ = g;
    match o {
        SeaLevel | SeaReset | FloodAnkle | FloodStreet | FloodRoof | FloodAtlantis | DrainOcean | SubWater => raw::has(&[F::WaterWalk]),
        WorldGravity | GravZero | GravMoon | GravLow | GravEarth | GravHeavy | GravGlue | MoonBurst => raw::has(&[F::WorldGravity]),
        LodScale => raw::has(&[F::LodScale]),
        VehGravity | VehGravityReset => raw::has(&[F::EngineComp, F::Gravity]),
        Siren => raw::has(&[F::EngineComp, F::Siren]),
        LightMult => raw::has(&[F::EngineComp, F::LightMult]),
        GymRead | GymWeight | GymMuscle | GymCardio | GymFocus | GymMax => raw::has(&[F::StatValid, F::StatGet, F::StatSet, F::ProtagMale]),
        ModelOutfitRandom => raw::has(&[F::OutfitRandom, F::OutfitApply, F::MetapedData]),
        SubWardrobe => raw::has(&[F::LookupItem, F::MetapedData, F::MetapedType]),
        SubBody => raw::has(&[F::EntityFromId, F::SetParam]),
        _ => true,
    }
}

/// A toggle state read from the game, when there is one.
pub fn state(_g: &Game<'_>, _o: O) -> Option<bool> {
    None
}

// ---- State ---------------------------------------------------------------------------------------

static BURST_UNTIL: AtomicU64 = AtomicU64::new(0);
static WOBBLE_UNTIL: AtomicU64 = AtomicU64::new(0);
static MOON_UNTIL: AtomicU64 = AtomicU64::new(0);
static LAST_FRAME: AtomicU64 = AtomicU64::new(0);
static STEP_AT: AtomicU64 = AtomicU64::new(0);
static FX_ON: AtomicBool = AtomicBool::new(false);
static VOICE_AT: AtomicU64 = AtomicU64::new(0);
static TRACK_AT: AtomicU64 = AtomicU64::new(0);
static BP_INSIDE: AtomicBool = AtomicBool::new(false);
static ENGINE_CAR: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static TOWED: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
const HORN: controls::Control = controls::Control::named("INPUT_VEH_HORN");
static LOCKED_MODEL: AtomicU64 = AtomicU64::new(0);
static LOCK_AT: AtomicU64 = AtomicU64::new(0);
static STRIP_AT: AtomicU64 = AtomicU64::new(0);

const GRAPPLE_KEY: yasmani::Key = yasmani::Key::G;

fn me_h(g: &Game<'_>) -> Result<yasmani::ScriptHandle> {
    more::me_h(g).ok_or(Error::NotFound)
}

fn unavailable() -> Error {
    Error::Refused(UNAVAILABLE)
}

fn pain(g: &Game<'_>, kind: i32) -> Result<()> {
    let mut a = yasmani::commands::Args::new();
    a.handle(me_h(g)?).i32(kind).f32(0.0).bool(false);
    crate::extras::call(g, PLAY_PAIN, &a, 0).ok_or_else(unavailable)?;
    Ok(())
}

fn sea(g: &Game<'_>, m: i32) -> Result<()> {
    if !raw::sea_level(m as f32) {
        return Err(unavailable());
    }
    set_val(O::SeaLevel, m);
    say(g, &format!("Niveau de la mer : {m:+} m"));
    Ok(())
}

fn gravity(g: &Game<'_>, scale: f32, what: &str) -> Result<()> {
    if !raw::world_gravity(scale) {
        return Err(unavailable());
    }
    set_val(O::WorldGravity, (scale * 100.0) as i32);
    say(g, &format!("Gravité : {what}"));
    Ok(())
}

fn veh_engine(g: &Game<'_>, what: raw::Engine) -> Result<()> {
    let v = more::veh_h(g)?;
    if raw::vehicle_engine(g, v, what) {
        Ok(())
    } else {
        Err(unavailable())
    }
}

// ---- Behaviour -----------------------------------------------------------------------------------

/// Toggles with their own switch: `Ok(true)` handled here.
pub fn switch(g: &Game<'_>, o: O, want: bool) -> Result<bool> {
    match o {
        O::SpoonCollision => {
            let h = crate::spooner::selected().ok_or(Error::Refused("aucun objet sélectionné"))?;
            crate::extras::set_collision(g, h, want);
            set_on(o, want);
            Ok(true)
        }
        O::ShowDescription | O::ShowFooter | O::ShowCounter | O::ShowLogo | O::BannerGradient | O::CenterOptions | O::BoldOptions
        | O::ThemeAccentBar | O::KeyHints => {
            set_on(o, want);
            crate::theme::apply(g);
            Ok(true)
        }
        O::GeoFence => {
            crate::misc::set_fence(g, want)?;
            set_on(o, want);
            Ok(true)
        }
        O::FreezeVeh => {
            let v = more::veh_h(g)?;
            crate::extras::freeze(g, v, want);
            set_on(o, want);
            Ok(true)
        }
        O::WaveArena => {
            set_on(o, want);
            if want {
                crate::act::restart_waves();
                crate::act::next_wave(g)?;
            } else {
                crate::act::clear_horde(g);
            }
            Ok(true)
        }
        O::NeverWear if !want => {
            if let Some(m) = more::me_h(g) {
                more::e_bool(g, crate::act::n::WEAPON_NEVER_WEARS, m, false);
            }
            set_on(o, false);
            Ok(true)
        }
        O::LockSkin => {
            let m = g.player()?.model()?;
            LOCKED_MODEL.store(if want { m.hash() } else { 0 }, Relaxed);
            set_on(o, want);
            say(g, &format!("Personnage permanent : {}", if want { "activé" } else { "désactivé" }));
            Ok(true)
        }
        O::InfiniteFuel => {
            crate::lsc::INFINITE_FUEL.store(want, Relaxed);
            set_on(o, want);
            if !want {
                if let Ok(v) = more::veh_h(g) {
                    let mut a = yasmani::commands::Args::new();
                    a.handle(v).f32(0.0);
                    crate::extras::call(g, crate::lsc::SET_MIN_PETROL_FRACTION, &a, 0);
                }
            }
            say(g, &format!("Carburant infini : {}", if want { "activé" } else { "désactivé" }));
            Ok(true)
        }
        O::Siren => {
            veh_engine(g, raw::Engine::Siren(want))?;
            set_on(o, want);
            say(g, &format!("Sirène : {}", if want { "allumée" } else { "éteinte" }));
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Puts back what a toggle changed.
pub fn release(g: &Game<'_>, o: O) {
    match o {
        O::Drunk => {
            if FX_ON.swap(false, Relaxed) {
                g.clear_timecycle_modifier();
            }
        }
        O::BulletproofInside => {
            if BP_INSIDE.swap(false, Relaxed) {
                if let Ok(me) = g.player() {
                    let _ = me.set_proof(yasmani::DamageType::BULLET, false);
                }
            }
        }
        O::ZeroGFloat => {
            if let Ok(me) = g.player() {
                if let Ok(h) = me.entity().handle() {
                    more::e_bool(g, more::h::SET_PED_GRAVITY, h, true);
                }
            }
        }
        _ => {}
    }
}

/// Value rows: `chosen` when Enter was pressed on the row.
pub fn apply(g: &Game<'_>, o: O, v: i32, chosen: bool) -> Result<()> {
    match o {
        O::PlayerScale => {
            let me = me_h(g)?;
            if !raw::set_entity_scale(g, me, v as f32 / 100.0) {
                return Err(unavailable());
            }
            if chosen {
                say(g, &format!("Échelle : {},{:02}x", v / 100, v % 100));
            }
        }
        O::SeaLevel => {
            if !raw::sea_level(v as f32) {
                return Err(unavailable());
            }
        }
        O::WorldGravity => {
            if !raw::world_gravity(v as f32 / 100.0) {
                return Err(unavailable());
            }
        }
        O::LodScale => {
            if !raw::lod_scale(v as f32 / 100.0) {
                return Err(unavailable());
            }
        }
        O::VehGravity => veh_engine(g, raw::Engine::Gravity(v as f32 / 10.0))?,
        O::LightMult => veh_engine(g, raw::Engine::Lights(v as f32 / 10.0))?,
        O::WaveStrength => {
            more::f32_only(g, WATER_OVERRIDE_SET_STRENGTH, v as f32);
        }
        O::VoiceType if chosen => pain(g, v)?,
        O::VehWet => {
            let mut a = yasmani::commands::Args::new();
            a.handle(more::veh_h(g)?).f32(v as f32 / 10.0);
            crate::extras::call(g, SET_VEHICLE_WET_LEVEL, &a, 0).ok_or_else(unavailable)?;
        }
        O::WearA | O::WearB | O::WearC => {
            let h = match o {
                O::WearA => crate::act::n::WEAPON_WEAR_A,
                O::WearB => crate::act::n::WEAPON_WEAR_B,
                _ => crate::act::n::WEAPON_WEAR_C,
            };
            crate::act::wear(g, h, v as f32 / 10.0)?;
        }
        O::ThemePreset | O::MenuX | O::MenuY | O::MenuScale | O::PanelAlpha | O::ColAccent | O::ColAccent2 | O::ColBanner | O::ColPanel
        | O::ColHighlight | O::ColText => crate::theme::apply(g),
        O::VehDirt => {
            let mut a = yasmani::commands::Args::new();
            a.handle(more::veh_h(g)?).f32(v as f32);
            crate::extras::call(g, SET_VEHICLE_DIRT_LEVEL, &a, 0).ok_or_else(unavailable)?;
        }
        O::FuelBurn => crate::lsc::FUEL_BURN.store(v.clamp(0, 300) as u32, Relaxed),
        O::GymWeight | O::GymMuscle | O::GymCardio | O::GymFocus if chosen => {
            let k = o as usize - O::GymWeight as usize;
            gym_write(g, k, v)?;
            say(g, &format!("{} : {v}", more::label(o)));
        }
        _ => {}
    }
    Ok(())
}

/// Actions.
pub fn act(g: &Game<'_>, o: O) -> Result<()> {
    let now = g.now_ms();
    match o {
        O::ScaleBurst => {
            BURST_UNTIL.store(now + 4000, Relaxed);
            say(g, "Rafale d'échelle");
        }
        O::DrunkWarp => {
            let me = g.player()?;
            let p = me.position()?;
            let ang = more::rand(g, 360) as f32 * core::f32::consts::PI / 180.0;
            let r = 2.0 + more::rand(g, 40) as f32 / 10.0;
            more::go(g, p + Vec3::new(libm_cos(ang) * r, libm_sin(ang) * r, 0.5))?;
        }
        O::WobblyVision => {
            WOBBLE_UNTIL.store(now + 10_000, Relaxed);
            let _ = g.shake_gameplay_camera(0, 2.0);
            let _ = g.set_timecycle_modifier("Overlay_DroneDesat");
            FX_ON.store(true, Relaxed);
        }
        O::SeaReset => sea(g, 0)?,
        O::FloodAnkle => sea(g, 3)?,
        O::FloodStreet => sea(g, 8)?,
        O::FloodRoof => sea(g, 25)?,
        O::FloodAtlantis => sea(g, 60)?,
        O::DrainOcean => sea(g, -50)?,
        O::GravZero => gravity(g, 0.0, "zéro-G")?,
        O::GravMoon => gravity(g, 0.25, "Lune")?,
        O::GravLow => gravity(g, 5.0 / 9.8, "faible")?,
        O::GravEarth => gravity(g, 1.0, "Terre")?,
        O::GravHeavy => gravity(g, 18.0 / 9.8, "lourde")?,
        O::GravGlue => gravity(g, 3.0, "super-glu")?,
        O::MoonBurst => {
            gravity(g, 0.25, "Lune (15 s)")?;
            MOON_UNTIL.store(now + 15_000, Relaxed);
            if !on(O::PlayerLowGravity) {
                set_on(O::PlayerLowGravity, true);
            }
        }
        O::VehGravityReset => {
            veh_engine(g, raw::Engine::GravityWorld)?;
            set_val(O::VehGravity, 98);
            say(g, "Gravité du véhicule : celle du monde");
        }
        O::VoiceNow => pain(g, val(O::VoiceType))?,
        O::ExplodeLookedAt => {
            let (_, _, e) = crate::extras::aim_hit(g, 200.0).ok_or(Error::NotFound)?;
            let v = e.and_then(|e| e.as_vehicle()).ok_or(Error::Refused("aucun véhicule visé"))?;
            g.add_explosion(v.position()?, 7, 1.0, true, false, 1.0)?;
        }
        O::CarryNearest => crate::act::toggle_carry(g)?,
        O::IgniteSelf => crate::act::ignite(g, me_h(g)?)?,
        O::IgniteVehicle => crate::act::ignite(g, more::veh_h(g)?)?,
        O::IgniteNearby => {
            let me = g.player()?;
            let guards = more::defenders();
            let mut n = 0;
            for p in g.nearby_peds(15.0)? {
                let Ok(h) = p.entity().handle() else { continue };
                if p.entity() != me.entity() && !guards.contains(&h) {
                    n += crate::act::ignite(g, h).is_ok() as usize;
                }
            }
            say(g, &format!("{n} en feu"));
        }
        O::ClearSpawned => {
            let mut n = crate::act::clear_horde(g);
            let h = yasmani::ScriptHandle([more::LAST_VEHICLE[0].load(Relaxed), more::LAST_VEHICLE[1].load(Relaxed)]);
            if let Some(v) = g.vehicle_from_handle(h) {
                if g.player()?.vehicle()?.map(|x| x.entity()) != Some(v.entity()) {
                    n += v.entity().delete().is_ok() as usize;
                }
            }
            let _ = more::act(g, O::DismissAttackers);
            say(g, &format!("{n} entité(s) effacée(s)"));
        }
        O::ChaosEvent => {
            let w = crate::misc::random_event(g)?;
            say(g, w);
        }
        O::ChaosVehicle => {
            let models = g.vehicle_models();
            let me = g.player()?;
            if !models.is_empty() {
                let m = models[more::rand(g, models.len() as u32) as usize].model;
                g.spawn_vehicle(m, me.ahead(15.0)?, me.heading()?)?;
            }
        }
        O::CopyModel => crate::misc::copy_report(g, "Modèle", format!("0x{:016X}", g.player()?.model()?.hash())),
        O::CopyLastVehicle => crate::misc::copy_report(g, "Dernier véhicule", format!("0x{:016X}", more::LAST_MODEL.load(Relaxed))),
        O::CopyLastProp => {
            let h = crate::spooner::selected().ok_or(Error::Refused("aucun objet sélectionné"))?;
            crate::misc::copy_report(g, "Objet", format!("0x{:016X}", g.entity_from_handle(h)?.model()?.hash()));
        }
        O::CopyPos => {
            let p = more::here(g)?;
            crate::misc::copy_report(g, "Position", format!("{:.2}, {:.2}, {:.2}", p.x, p.y, p.z));
        }
        O::CopyWorn => {
            let items = raw::worn_items(g, me_h(g)?).ok_or_else(unavailable)?;
            let list: alloc::vec::Vec<String> = items.iter().map(|(k, _)| format!("{k:08X}")).collect();
            crate::misc::copy_report(g, "Pièces", list.join(","));
        }
        O::PortalA => crate::misc::drop_portal(g, 0)?,
        O::PortalB => crate::misc::drop_portal(g, 1)?,
        O::PortalClear => crate::misc::clear_portals(g),
        O::TpToFreecam => {
            let v = g.rendered_camera();
            more::go(g, v.position)?;
        }
        O::TpToSelected => {
            let h = crate::spooner::selected().ok_or(Error::Refused("aucun objet sélectionné"))?;
            let p = g.entity_from_handle(h)?.position()?;
            more::go(g, p + Vec3::new(1.5, 0.0, 0.5))?;
        }
        O::TpDeepOcean => more::go(g, Vec3::new(-9500.0, -4000.0, 5.0))?,
        O::TpNearestPlace => crate::misc::nearest_place(g)?,
        O::WaypointXY => {
            g.ask_text("Repère : x, y", "", |g, text| {
                let Some(t) = text else { return Ok(()) };
                let f: alloc::vec::Vec<f32> = t.split(|c: char| c == ',' || c.is_whitespace()).filter_map(|s| s.parse().ok()).collect();
                if f.len() >= 2 {
                    let ok = raw::set_waypoint(f[0], f[1], 0.0) || g.set_waypoint(Vec3::new(f[0], f[1], 0.0)).is_ok();
                    say(g, if ok { "Repère posé" } else { UNAVAILABLE });
                }
                Ok(())
            })?;
        }
        O::TpLeft | O::TpRight => {
            let me = g.player()?;
            let (p, ahead) = (me.position()?, me.ahead(1.0)?);
            let f = ahead - p;
            let side = Vec3::new(f.y, -f.x, 0.0) * val(O::Step) as f32;
            more::go(g, if o == O::TpRight { p + side } else { p - side })?;
        }
        O::RandomTime => {
            let h = more::rand(g, 24);
            let m = more::rand(g, 60);
            g.set_clock(h, m)?;
            say(g, &format!("{h:02}:{m:02}"));
        }
        O::MenuTitle => {
            g.ask_text("Titre du menu", "YASMANI", |g, text| {
                if let Some(t) = text {
                    let _ = g.store().set("theme.title", t.trim());
                    crate::theme::apply(g);
                }
                Ok(())
            })?;
        }
        O::MenuSnap => {
            set_val(O::MenuX, 126);
            set_val(O::MenuY, 123);
            crate::theme::apply(g);
        }
        O::ThemeSave => crate::theme::save_as(g)?,
        O::ThemeReset => crate::theme::reset(g),
        O::DollyAdd => crate::hud::add_key(g),
        O::DollyPlay => crate::hud::play(g)?,
        O::DollyStop => crate::hud::stop(g),
        O::DollyClear => crate::hud::clear(g),
        O::DollyStatus => say(g, &crate::hud::status()),
        O::TestSound => {
            let _ = yasmani::audio::play_frontend(g, 0xC39B_8368, 0x2290_93E8);
        }
        O::TowAimed => {
            let mine = more::veh_h(g)?;
            let (_, _, e) = crate::extras::aim_hit(g, 120.0).ok_or(Error::NotFound)?;
            let v = e.and_then(|e| e.as_vehicle()).ok_or(Error::Refused("aucun véhicule visé"))?;
            let h = v.entity().handle()?;
            crate::act::attach(g, h, mine, Vec3::new(0.0, -7.0, 0.2), Vec3::new(0.0, 0.0, 0.0))?;
            TOWED[0].store(h.0[0], Relaxed);
            TOWED[1].store(h.0[1], Relaxed);
            say(g, "Véhicule remorqué");
        }
        O::TowRelease => {
            let h = yasmani::ScriptHandle([TOWED[0].load(Relaxed), TOWED[1].load(Relaxed)]);
            crate::act::detach(g, h);
            say(g, "Remorque lâchée");
        }
        O::SaveLoadout => crate::act::save_loadout(g)?,
        O::EquipLoadout => crate::act::equip_loadout(g)?,
        O::ArmNearbyHeld => crate::act::arm_nearby_held(g)?,
        O::SpoonAddVehicle | O::SpoonGrab | O::SpoonBring | O::SpoonClone => crate::act::spoon_action(g, o)?,
        O::Restrain | O::Unrestrain => {
            let me = g.player()?;
            let p = g.nearby_peds(10.0)?.into_iter().find(|p| p.entity() != me.entity()).ok_or(Error::NotFound)?;
            let mut a = yasmani::commands::Args::new();
            a.handle(p.entity().handle()?);
            crate::extras::call(g, if o == O::Restrain { crate::act::n::CUFF_PED } else { crate::act::n::UNCUFF_PED }, &a, 0).ok_or_else(unavailable)?;
            say(g, if o == O::Restrain { "Menotté" } else { "Libéré" });
        }
        O::PetCompanion => {
            let me = g.player()?;
            let dogs: alloc::vec::Vec<u64> = crate::ped_names::PED_NAMES.iter().filter(|(n, _)| n.contains("_dog_")).map(|(_, k)| *k).collect();
            if dogs.is_empty() {
                return Err(unavailable());
            }
            let model = yasmani::Model::from_hash(dogs[more::rand(g, dogs.len() as u32) as usize]);
            let at = me.ahead(2.0)?;
            g.after(0, move |g| {
                let p = g.spawn_ped(model, at, 0.0)?;
                more::make_bodyguard(g, &p)?;
                say(g, "Chien de compagnie");
                Ok(())
            });
        }
        O::ZombieHorde => {
            let n = crate::act::spawn_horde(g, 5, 25.0, true)?;
            say(g, &format!("Horde : {n}"));
        }
        O::ClearHorde => {
            let n = crate::act::clear_horde(g);
            say(g, &format!("{n} supprimé(s)"));
        }
        O::WaveNext => crate::act::next_wave(g)?,
        O::WaveRestart => {
            crate::act::clear_horde(g);
            crate::act::restart_waves();
            crate::act::next_wave(g)?;
        }
        O::WaveStatus => say(g, &crate::act::wave_status(g)),
        O::CleanWeapon => {
            for h in [crate::act::n::WEAPON_WEAR_A, crate::act::n::WEAPON_WEAR_B, crate::act::n::WEAPON_WEAR_C] {
                crate::act::wear(g, h, 0.0)?;
            }
            say(g, "Arme nettoyée");
        }
        O::OrbitalStrike => crate::act::orbital_strike(g)?,
        O::FireAtCrosshair => crate::act::fire_at_crosshair(g)?,
        O::PropAboveCrosshair => crate::act::prop_above_crosshair(g)?,
        O::AttachToMe | O::AttachToVeh => {
            crate::act::attach_selected(g, o == O::AttachToVeh)?;
            say(g, "Objet attaché");
        }
        O::DetachSelected => {
            let h = crate::spooner::selected().ok_or(Error::NotFound)?;
            crate::act::detach(g, h);
        }
        O::DetachAll => {
            let mut n = 0;
            for (h, ..) in crate::spooner::placed() {
                n += crate::act::detach(g, h) as usize;
            }
            say(g, &format!("{n} objet(s) détaché(s)"));
        }
        O::AttachReset => {
            for x in [O::AttachX, O::AttachY, O::AttachZ, O::AttachPitch, O::AttachRoll, O::AttachYaw] {
                set_val(x, 0);
            }
        }
        O::PresetCarryAhead | O::PresetHat | O::PresetRoof | O::PresetBumper => {
            let (x, y, z, veh) = match o {
                O::PresetCarryAhead => (0, 6, 2, false),
                O::PresetHat => (0, 0, 9, false),
                O::PresetRoof => (0, 0, 12, true),
                _ => (0, 28, -3, true),
            };
            set_val(O::AttachX, x);
            set_val(O::AttachY, y);
            set_val(O::AttachZ, z);
            crate::act::attach_selected(g, veh)?;
            say(g, "Objet attaché");
        }
        O::RandomPaint => {
            let n = crate::lsc::random_paint(g, more::veh_h(g)?)?;
            say(g, &format!("{n} couche(s) de peinture changée(s)"));
        }
        O::Refuel => {
            let mut a = yasmani::commands::Args::new();
            a.handle(more::veh_h(g)?).f32(1.0);
            crate::extras::call(g, crate::lsc::SET_PETROL_FRACTION, &a, 0).ok_or_else(unavailable)?;
            say(g, "Plein fait");
        }
        O::FuelShow => {
            let (cap, level) = crate::lsc::fuel(g, more::veh_h(g)?).ok_or_else(unavailable)?;
            say(g, &format!("Carburant : {level:.1} / {cap:.1} ({:.0} %)", if cap > 0.0 { level / cap * 100.0 } else { 0.0 }));
        }
        O::VoiceRandom => pain(g, more::rand(g, 14) as i32)?,
        O::AnimalWarn => {
            let me = g.player()?;
            let target = g.nearby_peds(30.0)?.into_iter().find(|p| p.entity() != me.entity()).ok_or(Error::NotFound)?;
            let mut a = yasmani::commands::Args::new();
            a.handle(me.entity().handle()?).handle(target.entity().handle()?).i32(4000);
            crate::extras::call(g, TASK_COMBAT_ANIMAL_WARN, &a, 0).ok_or_else(unavailable)?;
        }
        O::GymRead => {
            let scope = gym_scope(g)?;
            let mut got = [0i32; 4];
            for (k, t) in GYM_TRACKS.iter().enumerate() {
                got[k] = raw::stat_get(STAT_CURRENT_LEVEL, *t, scope).ok_or_else(unavailable)?;
                if (1..=5).contains(&got[k]) {
                    set_val([O::GymWeight, O::GymMuscle, O::GymCardio, O::GymFocus][k], got[k]);
                }
            }
            say(g, &format!("Poids {}, muscle {}, cardio {}, concentration {}", got[0], got[1], got[2], got[3]));
        }
        O::GymMax => {
            for k in 0..4 {
                gym_write(g, k, 5)?;
            }
            say(g, "Forme au maximum (5)");
        }
        O::RandomNearbyOutfits => {
            let me = g.player()?;
            let mut n = 0;
            for p in g.nearby_peds(30.0)? {
                if p.entity() == me.entity() {
                    continue;
                }
                if let Ok(h) = p.entity().handle() {
                    n += (raw::apply_outfit(g, h, 0, false) == Some(true)) as usize;
                }
            }
            say(g, &format!("{n} tenue(s) changée(s)"));
        }
        O::ModelOutfitRandom => match raw::apply_outfit(g, me_h(g)?, 0, true) {
            Some(true) => say(g, "Tenue aléatoire du modèle"),
            Some(false) => say(g, "Aucune tenue pour ce modèle"),
            None => return Err(unavailable()),
        },
        O::PeakJump => {
            let p = more::here(g)?;
            more::go(g, p + Vec3::new(0.0, 0.0, 900.0))?;
        }
        _ => {}
    }
    Ok(())
}

/// Held toggles, every frame (`frame`) and every 500 ms.
pub fn hold(g: &Game<'_>, o: O, frame: bool) {
    if !frame {
        return;
    }
    let _ = o;
    match o {
        O::BirdFlight => bird_flight(g),
        O::Grapple => grapple(g),
        O::SuperPunch => super_punch(g),
        O::PlayerLowGravity => low_gravity(g),
        O::ZeroGFloat => zero_g(g),
        O::Drunk => drunk(g),
        O::DriveOnWater => drive_on_water(g),
        O::BreatheFire => {
            if controls::key_down(g, yasmani::Key::F) && g.now_ms().saturating_sub(VOICE_AT.load(Relaxed)) > 250 {
                if let Ok(me) = g.player() {
                    if let Ok(at) = me.ahead(3.0) {
                        let _ = g.add_explosion(at + Vec3::new(0.0, 0.0, 0.6), 9, 0.3, true, true, 0.0);
                    }
                }
            }
        }
        O::KeepEngineOn => {
            if let Some(v) = g.vehicle_from_handle(yasmani::ScriptHandle([ENGINE_CAR[0].load(Relaxed), ENGINE_CAR[1].load(Relaxed)])) {
                if more::my_vehicle(g).is_none() {
                    let _ = v.set_engine_on(true, true, false);
                }
            }
            if let Ok(h) = more::veh_h(g) {
                ENGINE_CAR[0].store(h.0[0], Relaxed);
                ENGINE_CAR[1].store(h.0[1], Relaxed);
            }
        }
        O::AutoFlip => {
            if let Some(v) = more::my_vehicle(g) {
                if v.entity().basis().is_ok_and(|b| b[2].z < -0.2) && v.speed().unwrap_or(9.0) < 2.0 {
                    let _ = v.flip_upright();
                }
            }
        }
        O::BulletproofInside => {
            if let Ok(me) = g.player() {
                let inside = me.vehicle().ok().flatten().is_some();
                if inside != BP_INSIDE.load(Relaxed) {
                    BP_INSIDE.store(inside, Relaxed);
                    let _ = me.set_proof(yasmani::DamageType::BULLET, inside);
                }
            }
        }
        O::VehGlide => veh_glide(g),
        O::VehFly => veh_fly(g),
        O::VehWeapons => {
            if controls::just_pressed(g, HORN) {
                if let Some(v) = more::my_vehicle(g) {
                    if let (Ok(p), Ok(b)) = (v.position(), v.entity().basis()) {
                        let at = p + b[1] * 35.0;
                        let _ = g.add_explosion(at, 0, 1.0, true, false, 1.0);
                    }
                }
            }
        }
        O::PaintGun => {
            if let Some(m) = more::me_h(g) {
                let mut a = yasmani::commands::Args::new();
                a.handle(m);
                if crate::extras::call(g, crate::extras::n::IS_PED_SHOOTING, &a, 1).is_some_and(|r| r.bool()) {
                    if let Some((_, _, Some(e))) = crate::extras::aim_hit(g, 200.0) {
                        if let (Some(_), Ok(h)) = (e.as_vehicle(), e.handle()) {
                            let _ = crate::lsc::random_paint(g, h);
                        }
                    }
                }
            }
        }
        O::AutoTracker => {
            let now = g.now_ms();
            if now.saturating_sub(TRACK_AT.load(Relaxed)) > 3000 {
                TRACK_AT.store(now, Relaxed);
                if let Ok(v) = more::veh_h(g) {
                    let _ = crate::lsc::remove_trackers(g, v);
                }
            }
        }
        O::AnimalAttack => {
            if controls::just_pressed(g, controls::ATTACK) {
                if let (Ok(me), Ok(h)) = (g.player(), me_h(g)) {
                    if let Some(t) = g.nearby_peds(20.0).ok().and_then(|v| v.into_iter().find(|p| p.entity() != me.entity())) {
                        if let Ok(th) = t.entity().handle() {
                            let mut a = yasmani::commands::Args::new();
                            a.handle(h).handle(th).i32(0).bool(false);
                            crate::extras::call(g, TASK_COMBAT_ANIMAL_CHARGE_PED, &a, 0);
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// Every frame and every 500 ms, whatever is on.
pub fn tick(g: &Game<'_>, frame: bool) {
    let now = g.now_ms();
    if !frame {
        let w = val(O::WaveStrength);
        if w > 0 {
            more::f32_only(g, WATER_OVERRIDE_SET_STRENGTH, w as f32);
        }
        if WOBBLE_UNTIL.load(Relaxed) != 0 && now > WOBBLE_UNTIL.load(Relaxed) {
            WOBBLE_UNTIL.store(0, Relaxed);
            if !on(O::Drunk) && FX_ON.swap(false, Relaxed) {
                g.clear_timecycle_modifier();
            }
        }
        let locked = LOCKED_MODEL.load(Relaxed);
        if on(O::LockSkin) && locked != 0 && now.saturating_sub(LOCK_AT.load(Relaxed)) > 2000 {
            LOCK_AT.store(now, Relaxed);
            if let Ok(m) = g.player().and_then(|p| p.model()) {
                if m.hash() != locked {
                    let _ = g.set_player_model(yasmani::Model::from_hash(locked));
                }
            }
        }
        if on(O::VoiceAuto) && now.saturating_sub(VOICE_AT.load(Relaxed)) > 8000 {
            VOICE_AT.store(now, Relaxed);
            let _ = pain(g, more::rand(g, 14) as i32);
        }
        if on(O::StripNearbyAuto) && now.saturating_sub(STRIP_AT.load(Relaxed)) > 2000 {
            STRIP_AT.store(now, Relaxed);
            if let Ok(me) = g.player() {
                for p in g.nearby_peds(15.0).unwrap_or_default() {
                    if p.entity() != me.entity() {
                        if let Ok(h) = p.entity().handle() {
                            let _ = raw::strip(g, h);
                        }
                    }
                }
            }
        }
        if MOON_UNTIL.load(Relaxed) != 0 && now > MOON_UNTIL.load(Relaxed) {
            MOON_UNTIL.store(0, Relaxed);
            let _ = raw::world_gravity(1.0);
            set_val(O::WorldGravity, 100);
            set_on(O::PlayerLowGravity, false);
            say(g, "Gravité lunaire terminée");
        }
        return;
    }
    LAST_FRAME.store(now, Relaxed);
    // Scale: held every frame (the game puts the matrix back).
    let burst = BURST_UNTIL.load(Relaxed);
    let scale = if burst > now {
        if (burst - now) / 500 % 2 == 0 { 0.4 } else { 2.0 }
    } else {
        val(O::PlayerScale) as f32 / 100.0
    };
    if (scale - 1.0).abs() > 0.01 {
        if let Some(me) = more::me_h(g) {
            raw::set_entity_scale(g, me, scale);
        }
    } else if burst != 0 && burst <= now {
        BURST_UNTIL.store(0, Relaxed);
    }
    let lod = val(O::LodScale);
    if lod != 100 {
        raw::lod_scale(lod as f32 / 100.0);
    }
    crate::lists::tick(g, frame);
}

fn dt(g: &Game<'_>) -> f32 {
    let now = g.now_ms();
    let last = STEP_AT.swap(now, Relaxed);
    ((now.saturating_sub(last)) as f32 / 1000.0).clamp(0.0, 0.1)
}

fn bird_flight(g: &Game<'_>) {
    let Ok(me) = g.player() else { return };
    if me.vehicle().ok().flatten().is_some() || !controls::pressed(g, controls::JUMP) {
        let _ = dt(g);
        return;
    }
    let step = dt(g);
    let (Ok(p), Ok(ahead)) = (me.position(), me.ahead(1.0)) else { return };
    let fwd = ahead - p;
    let sprint = controls::pressed(g, controls::SPRINT);
    let speed = if sprint { 22.0 } else { 12.0 };
    let _ = me.set_position(p + Vec3::new(fwd.x * speed * step, fwd.y * speed * step, 9.0 * step));
}

fn grapple(g: &Game<'_>) {
    let held = controls::key_down(g, GRAPPLE_KEY);
    if !held {
        let _ = dt(g);
        return;
    }
    let step = dt(g);
    let Some((hit, _, _)) = crate::extras::aim_hit(g, 120.0) else { return };
    let Ok(me) = g.player() else { return };
    let Ok(p) = me.position() else { return };
    let d = hit - p;
    let len = d.length();
    if len < 2.0 {
        return;
    }
    let _ = me.set_position(p + d * (30.0 * step / len).min(1.0));
}

fn super_punch(g: &Game<'_>) {
    if !controls::just_pressed(g, controls::ATTACK) || g.is_aiming() {
        return;
    }
    let Ok(me) = g.player() else { return };
    if me.vehicle().ok().flatten().is_some() {
        return;
    }
    let (Ok(p), Ok(ahead)) = (me.position(), me.ahead(1.5)) else { return };
    let Ok(peds) = g.nearby_peds(3.0) else { return };
    let fwd = ahead - p;
    for t in peds.iter().filter(|t| t.entity() != me.entity()) {
        let Ok(tp) = t.position() else { continue };
        if (tp - ahead).length() > 2.0 {
            continue;
        }
        let e = t.entity();
        let _ = e.activate_physics();
        let _ = e.apply_force(yasmani::query::Force::Impulse, fwd * 60.0 + Vec3::new(0.0, 0.0, 18.0), Vec3::new(0.0, 0.0, 0.0), false);
    }
}

fn low_gravity(g: &Game<'_>) {
    let step = dt(g);
    let s = raw::world_gravity_scale().unwrap_or(val(O::WorldGravity) as f32 / 100.0).clamp(0.0, 3.0);
    if (s - 1.0).abs() < 0.02 {
        return;
    }
    let Ok(me) = g.player() else { return };
    if me.vehicle().ok().flatten().is_some() {
        return;
    }
    let Ok(v) = me.velocity() else { return };
    let Ok(p) = me.position() else { return };
    if s < 1.0 {
        // Falling slower: give back part of each frame's drop.
        if v.z < -0.5 {
            let _ = me.set_position(p + Vec3::new(0.0, 0.0, -v.z * (1.0 - s) * step));
        }
        if controls::just_pressed(g, controls::JUMP) {
            more::start_lift(g, 6.0 / s.max(0.15).min(1.0));
        }
    } else if v.z.abs() > 0.5 {
        let _ = me.set_position(p + Vec3::new(0.0, 0.0, -(s - 1.0) * 9.8 * step * step * 10.0));
    }
}

fn zero_g(g: &Game<'_>) {
    let Ok(me) = g.player() else { return };
    if let Ok(h) = me.entity().handle() {
        more::e_bool(g, more::h::SET_PED_GRAVITY, h, false);
    }
    let step = dt(g);
    if let Ok(p) = me.position() {
        let t = g.now_ms() as f32 / 1000.0;
        let _ = me.set_position(p + Vec3::new(0.0, 0.0, libm_sin(t * 1.3) * 0.6 * step + 0.4 * step));
    }
}

fn drunk(g: &Game<'_>) {
    if !FX_ON.swap(true, Relaxed) {
        let _ = g.set_timecycle_modifier("Overlay_DroneDesat");
        let _ = g.shake_gameplay_camera(0, 1.0);
    }
    let Ok(me) = g.player() else { return };
    if me.vehicle().ok().flatten().is_some() {
        return;
    }
    let step = dt(g);
    let t = g.now_ms() as f32 / 1000.0;
    if let (Ok(p), Ok(ahead)) = (me.position(), me.ahead(1.0)) {
        let fwd = ahead - p;
        let side = Vec3::new(-fwd.y, fwd.x, 0.0);
        let _ = me.set_position(p + side * (libm_sin(t * 2.1) * 0.9 * step));
    }
}

fn drive_on_water(g: &Game<'_>) {
    let Some(v) = more::my_vehicle(g) else { return };
    let Ok(p) = v.position() else { return };
    let mut h = 0f32;
    let mut a = yasmani::commands::Args::new();
    a.vec3(p).ptr(&mut h as *mut f32);
    if crate::extras::call(g, GET_WATER_HEIGHT, &a, 1).is_some_and(|r| r.bool()) && h.is_finite() && p.z < h + 0.6 {
        let _ = v.set_position(Vec3::new(p.x, p.y, h + 0.6));
        if let Ok(vel) = v.entity().velocity() {
            if vel.z < 0.0 {
                let _ = v.entity().set_velocity(Vec3::new(vel.x, vel.y, 0.0));
            }
        }
    }
}

fn veh_glide(g: &Game<'_>) {
    let Some(v) = more::my_vehicle(g) else { return };
    if !(controls::pressed(g, controls::JUMP) || controls::pressed(g, controls::Control::named("INPUT_VEH_HANDBRAKE"))) {
        return;
    }
    if let Ok(vel) = v.entity().velocity() {
        if vel.z < -3.0 {
            let _ = v.entity().set_velocity(Vec3::new(vel.x * 1.01, vel.y * 1.01, -3.0));
        }
    }
}

fn veh_fly(g: &Game<'_>) {
    let Some(v) = more::my_vehicle(g) else { return };
    let acc = controls::pressed(g, controls::VEH_ACCELERATE);
    let cam = g.gameplay_camera();
    let dir = yasmani::look_direction(cam.rotation);
    if acc {
        let speed = if controls::pressed(g, controls::SPRINT) { 70.0 } else { 35.0 };
        let _ = v.entity().set_velocity(dir * speed);
    } else if let Ok(vel) = v.entity().velocity() {
        // Hover: cancel the fall.
        let _ = v.entity().set_velocity(Vec3::new(vel.x * 0.98, vel.y * 0.98, vel.z.max(0.0) * 0.9));
    }
}

fn libm_sin(x: f32) -> f32 {
    // Range-reduced Taylor series: enough for a sway.
    let pi = core::f32::consts::PI;
    let k = (x / (2.0 * pi)) as i32 as f32;
    let mut x = x - k * 2.0 * pi;
    if x > pi {
        x -= 2.0 * pi;
    } else if x < -pi {
        x += 2.0 * pi;
    }
    let x2 = x * x;
    x * (1.0 - x2 / 6.0 * (1.0 - x2 / 20.0 * (1.0 - x2 / 42.0 * (1.0 - x2 / 72.0))))
}

pub fn sin(x: f32) -> f32 {
    libm_sin(x)
}

pub fn cos(x: f32) -> f32 {
    libm_cos(x)
}

fn libm_cos(x: f32) -> f32 {
    libm_sin(x + core::f32::consts::FRAC_PI_2)
}

// ---- Places --------------------------------------------------------------------------------------

pub const P_PLACES: u32 = 200;
const P_PLACES_ALL: u32 = 201;
/// Region pages: 210 + region; category pages: 300 + region * 20 + category.
const P_REGION0: u32 = 210;
const P_CAT0: u32 = 300;

/// The place indices behind the rows of the place page on screen.
static SHOWN: more::Shared<Vec<u16>> = more::Shared(core::cell::RefCell::new(Vec::new()));

fn place_rows(filter: impl Fn(usize) -> bool, query: &str) -> Vec<Row> {
    use crate::places::{PLACES, REGIONS};
    let q = query.to_lowercase();
    let mut shown = SHOWN.0.borrow_mut();
    shown.clear();
    let mut rows = Vec::new();
    for (i, p) in PLACES.iter().enumerate() {
        if !filter(i) || (!q.is_empty() && !p.0.to_lowercase().contains(&q) && !p.1.to_lowercase().contains(&q)) {
            continue;
        }
        shown.push(i as u16);
        let note = if p.7 { " (à confirmer)" } else { "" };
        rows.push(Row::action(String::from(p.0)).description(format!("{} · {}{note}", p.1, REGIONS[p.2 as usize])));
    }
    rows
}

/// Builds a page of this module (ids 200..).
pub fn build(g: &Game<'_>, id: u32) -> Option<Page> {
    use crate::places::{CATEGORIES, PLACES, REGIONS};
    let _ = g;
    match id {
        P_PLACES => {
            let mut rows = alloc::vec![Row::submenu("Rechercher tous les lieux").description("Tape un nom ou un quartier.")];
            for (r, name) in REGIONS.iter().enumerate() {
                let n = PLACES.iter().filter(|p| p.2 as usize == r).count();
                rows.push(Row::submenu(*name).detail(format!("{n}")));
            }
            Some(Page::new(id, "Lieux", rows))
        }
        P_PLACES_ALL => Some(Page::new(id, "Tous les lieux", place_rows(|_| true, "")).with_search()),
        _ if (P_REGION0..P_REGION0 + 20).contains(&id) => {
            let r = (id - P_REGION0) as usize;
            let rows = CATEGORIES
                .iter()
                .enumerate()
                .filter_map(|(c, name)| {
                    let n = PLACES.iter().filter(|p| p.2 as usize == r && p.3 as usize == c).count();
                    (n > 0).then(|| Row::submenu(*name).detail(format!("{n}")))
                })
                .collect();
            Some(Page::new(id, *REGIONS.get(r)?, rows))
        }
        _ if (P_CAT0..P_CAT0 + 20 * 20).contains(&id) => {
            let r = ((id - P_CAT0) / 20) as usize;
            let c = ((id - P_CAT0) % 20) as usize;
            let rows = place_rows(|i| PLACES[i].2 as usize == r && PLACES[i].3 as usize == c, "");
            Some(Page::new(id, *CATEGORIES.get(c)?, rows).with_search())
        }
        _ => crate::lists::build(g, id),
    }
}

fn is_place_list(id: u32) -> bool {
    id == P_PLACES_ALL || (P_CAT0..P_CAT0 + 400).contains(&id)
}

/// Handles the events of this module's pages. `Ok(Some(id))`: open page `id`.
pub fn event(g: &Game<'_>, menu: &mut Menu, ev: &Event) -> Result<Option<Option<u32>>> {
    use crate::places::{CATEGORIES, PLACES};
    match ev {
        Event::Search { page, text } if is_place_list(*page) => {
            let rows = if *page == P_PLACES_ALL {
                place_rows(|_| true, text)
            } else {
                let r = ((*page - P_CAT0) / 20) as usize;
                let c = ((*page - P_CAT0) % 20) as usize;
                place_rows(|i| PLACES[i].2 as usize == r && PLACES[i].3 as usize == c, text)
            };
            if let Some(p) = menu.page_mut() {
                p.set_rows(rows);
            }
            Ok(Some(None))
        }
        Event::Selected { page: P_PLACES, row } => Ok(Some(Some(if *row == 0 { P_PLACES_ALL } else { P_REGION0 + *row as u32 - 1 }))),
        Event::Selected { page, row } if (P_REGION0..P_REGION0 + 20).contains(page) => {
            let r = (*page - P_REGION0) as usize;
            let cats: Vec<usize> = (0..CATEGORIES.len()).filter(|&c| PLACES.iter().any(|p| p.2 as usize == r && p.3 as usize == c)).collect();
            Ok(cats.get(*row).map(|&c| Some(P_CAT0 + r as u32 * 20 + c as u32)))
        }
        Event::Selected { page, row } if is_place_list(*page) => {
            let idx = SHOWN.0.borrow().get(*row).copied();
            if let Some(i) = idx {
                go_place(g, i as usize)?;
            }
            Ok(Some(None))
        }
        _ => crate::lists::event(g, menu, ev),
    }
}

fn go_place(g: &Game<'_>, i: usize) -> Result<()> {
    let p = crate::places::PLACES[i];
    let (x, y, z) = (p.4, p.5, p.6);
    if on(O::PlaceWaypoint) {
        if !(raw::set_waypoint(x, y, if z != 0.0 { z } else { 0.0 }) || g.set_waypoint(Vec3::new(x, y, z)).is_ok()) {
            return Err(unavailable());
        }
        say(g, &format!("Repère posé : {}", p.0));
        return Ok(());
    }
    let me = g.player()?;
    if z == 0.0 && me.vehicle()?.is_none() && g.set_waypoint(Vec3::new(x, y, 0.0)).is_ok() && me.teleport_to_waypoint().is_ok() {
        say(g, &format!("Téléporté : {}", p.0));
        return Ok(());
    }
    let ground = if z != 0.0 { z } else { raw::ground_height(x, y).map_or(150.0, |h| h + 1.5) };
    more::go(g, Vec3::new(x, y, ground))?;
    say(g, &format!("Téléporté : {}", p.0));
    Ok(())
}

/// Options shown by name for search and favourites (none of this module's list pages pin).
pub fn _labels() -> &'static [&'static str] {
    &[]
}

pub(crate) fn _unused(_: &[O]) {
    let _ = names;
}
