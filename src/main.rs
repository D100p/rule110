fn rule_110(gauche: u8, centre: u8, droite: u8) -> u8 {
    match (gauche, centre, droite) {
        (1, 1, 1) => 0,
        (1, 1, 0) => 1,
        (1, 0, 1) => 1,
        (1, 0, 0) => 0,
        (0, 1, 1) => 1,
        (0, 1, 0) => 1,
        (0, 0, 1) => 1,
        (0, 0, 0) => 0,
        _ => 0,
    }
    // Pour construire les bits un par un on va regarder le triplet du dessus selon rule 110
}

fn ligne_suivante(ligne_davant: &Vec<u8>) -> Vec<u8> {
    // On met un & car on veut référencer et pas directement agir sur la variable (sinon bêtises)
    let longueur: usize = ligne_davant.len();
    let mut new_ligne: Vec<u8> = vec![0; longueur];

    for i in 0..longueur {
        let gauche: u8 = if i == 0 {
            0
            // Pour la case tout à gauche y a pas de "haut à gauche" donc par convention on met 0
        } else {
            ligne_davant[i - 1]
        };

        let centre: u8 = ligne_davant[i];
        let droite: u8 = if i == longueur - 1 {
            0
            // Idem pour le bord droit
        } else {
            ligne_davant[i + 1]
        };

        new_ligne[i] = rule_110(gauche, centre, droite);
    }

    new_ligne
}

fn afficher_ligne(ligne: &Vec<u8>) {
    for i in 0..ligne.len() {
        print!("{}", ligne[i]);
    }
    println!(); // pour sauter de ligne a chaqu fois
}

fn main() {
    let largeur: usize = 60;
    let generations: usize = 30;

    let mut ligne: Vec<u8> = vec![0; largeur];
    ligne[largeur - 8] = 1; // On met un état initial quelconque geenre que des 0 et un eul 1

    for _ in 0..generations {
        afficher_ligne(&ligne);
        ligne = ligne_suivante(&ligne);
        // pareil on utilise & pour ne pas consommer la ligne et la reutiliser ensuite
    }
}