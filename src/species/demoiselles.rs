use super::plans;
use super::veins::{Frame, demoiselle};
use super::{Body, Eye, insect, wing};
use crate::anatomy::{Insect, dome, mirrored, tube};
use crate::pattern::{blob, layer, spot, stroke};
use crate::wing::{Plan, Skin, WingDesign, skin};

const FORE_NODUS: f32 = 0.36;
const HIND_NODUS: f32 = 0.4;

fn fans(fore: Plan, hind: Plan, count: usize, weight: f32, cells: (f32, f32), skins: (Skin, Skin)) -> Vec<WingDesign> {
    let frame = |nodus| Frame { nodus, stigma: (0.8, 0.87), depth: 15.0, weight };
    vec![wing(hind, demoiselle(frame(HIND_NODUS), count), cells, skins.1), wing(fore, demoiselle(frame(FORE_NODUS), count), cells, skins.0)]
}

pub fn banded() -> Insect {
    let band = |from: f32, to: f32, belly: f32| {
        let patch = |grow: f32| {
            blob(&[(from - grow, -60.0), (to + grow, -60.0), (to + 8.0 + grow, -10.0), (to - 12.0 + grow, 26.0), (to - 40.0 + grow, belly), (from + 30.0 - grow, belly), (from - 4.0 - grow, 20.0)])
        };
        skin(0xccd4dc, 0x101820)
            .pigment(vec![
                layer(0xd8c8b8, vec![spot(to + 60.0, 0.0, 40.0, 24.0)]).soft(26.0).opacity(0.4),
                layer(0x5ca8bc, vec![patch(5.0)]).soft(16.0).ragged(4.0).opacity(0.85),
                layer(0x1230a4, vec![patch(-6.0)]).soft(15.0).ragged(4.0),
                layer(0x0a1878, vec![spot((from + to) * 0.5, -6.0, 46.0, 28.0)]).soft(20.0).opacity(0.75),
            ])
            .cross(0.78, 0.42)
            .texture(0.12, 0.3, 0.2)
            .dusk(0.5)
    };
    let wings = fans(plans::BANDED_DEMOISELLE_FORE, plans::BANDED_DEMOISELLE_HIND, 13, 1.15, (7.0, 5.0), (band(140.0, 256.0, 74.0), band(156.0, 278.0, 88.0)));
    let body = Body::new(541.0)
        .add(
            tube(
                &[(410.0, 541.0, 15.0), (438.0, 541.0, 10.0), (560.0, 541.0, 9.0), (700.0, 541.0, 10.0), (765.0, 541.0, 11.0), (785.0, 541.0, 8.0), (800.0, 541.0, 5.0)],
                &[438.0, 445.0, 502.0, 562.0, 622.0, 677.0, 720.0, 740.0, 758.0, 770.0],
                &[(410.0, 0x1c8458), (440.0, 0x147450), (446.0, 0x2098dc), (700.0, 0x1c90d0), (770.0, 0x188cb0), (778.0, 0x203444), (800.0, 0x184058)],
            )
            .ring(0x040c14, 2.6)
            .waist(0.12)
            .sides(0x0c3c74, 0.8)
            .shine(0.7),
        )
        .add(mirrored(541.0, &[(0.0, 360.0), (26.0, 362.0), (24.0, 390.0), (20.0, 412.0), (0.0, 418.0)], 10.0, 0x103450).plates(10.0, 8.0, 0x020408, &[0x14407c, 0x1c6458, 0x0c1424, 0x5c8458]))
        .knobs(&[(397.0, 10.0, 7.0)], 0x1430b0)
        .add(
            mirrored(541.0, &[(0.0, 317.0), (18.0, 318.0), (29.0, 334.0), (28.0, 354.0), (14.0, 366.0), (0.0, 368.0)], 14.0, 0x2058c0)
                .edge(0x1c7c74)
                .layers(vec![
                    layer(0x68b8e4, vec![spot(530.0, 338.0, 7.0, 12.0), spot(553.0, 340.0, 7.0, 10.0)]).soft(6.0).ragged(3.0),
                    layer(0x30a898, vec![spot(516.0, 346.0, 4.0, 14.0), spot(566.0, 346.0, 4.0, 14.0)]).soft(4.0),
                    layer(0x04081c, vec![
                        stroke(&[(541.0, 318.0, 0.8), (541.0, 366.0, 1.2)]),
                        stroke(&[(524.0, 326.0, 0.6), (521.0, 352.0, 1.0), (541.0, 354.0, 1.0)]),
                        stroke(&[(558.0, 326.0, 0.6), (561.0, 352.0, 1.0), (541.0, 354.0, 1.0)]),
                    ]),
                ]),
        )
        .add(mirrored(541.0, &[(0.0, 296.0), (12.0, 297.0), (20.0, 310.0), (14.0, 318.0), (0.0, 320.0)], 8.0, 0x145c58).plates(10.0, 6.0, 0x020808, &[0x1c8474, 0x0c3038, 0x40a08c]))
        .add(dome(541.0, 284.0, 41.0, 14.0, 0.0, 0x060a0c).edge(0x68842c))
        .eyes(Eye { apart: 22.0, y: 275.0, radius: (23.0, 14.0), turn: 6.0, hex: 0x103c9c }, |x, side, eye| {
            eye.layers(vec![
                layer(0x5cc0e0, vec![spot(x - side * 5.0, 274.0, 13.0, 6.0)]).soft(4.0),
                layer(0x3474dc, vec![spot(x + side * 12.0, 272.0, 6.0, 8.0)]).soft(4.0),
                layer(0x040c2c, vec![stroke(&[(x + side * 5.0, 266.0, 1.0), (x + side * 9.0, 280.0, 1.8)])]).soft(2.0),
            ])
        })
        .knobs(&[(262.0, 13.0, 6.0)], 0x102c60)
        .legs(&[(56.0, 348.0), (90.0, 366.0), (112.0, 318.0)], 2.2, 1.4, 0x1c2c70)
        .legs(&[(60.0, 440.0), (96.0, 412.0), (112.0, 420.0), (108.0, 434.0)], 1.8, 1.0, 0x18284c);
    let under = Body::new(541.0).legs(&[(24.0, 304.0), (44.0, 297.0), (82.0, 292.0), (92.0, 254.0)], 1.3, 0.7, 0x203444).legs(&[(24.0, 332.0), (50.0, 324.0), (90.0, 344.0)], 1.0, 0.7, 0x18242c);
    insect("banded-demoiselle", under, wings, body)
}

pub fn blue() -> Insect {
    let patch = |from: f32, to: f32| {
        skin(0xc0ced8, 0x10182c)
            .snap(0.0)
            .pigment(vec![
                layer(0x1420a0, vec![blob(&[(from + 90.0, -70.0), (to - 30.0, -70.0), (to - 4.0, -26.0), (to + 6.0, 10.0), (to - 18.0, 50.0), (to - 70.0, 96.0), (from + 60.0, 120.0), (from + 10.0, 66.0), (from - 12.0, 26.0), (from + 20.0, -2.0)])]).soft(9.0).ragged(3.0),
                layer(0x1c44b8, vec![blob(&[(from, 40.0), (from + 100.0, 60.0), (to - 60.0, 66.0), (to - 60.0, 130.0), (from, 130.0)])]).soft(18.0).opacity(0.75),
                layer(0x0c1470, vec![spot(from + 90.0, 0.0, 60.0, 14.0)]).soft(14.0).opacity(0.7),
            ])
            .vein_pigment(vec![layer(0x080c4c, vec![spot((from + to) * 0.5, 20.0, 130.0, 80.0)]).soft(6.0)])
            .cross(0.7, 0.42)
            .texture(0.12, 0.3, 0.22)
            .dusk(0.6)
    };
    let trim = |skin: Skin, from: f32, to: f32| {
        let white = layer(0xb8c8d4, vec![blob(&[(from - 200.0, -60.0), (from + 60.0, -60.0), (from + 60.0, -20.0), (from + 14.0, -2.0), (from - 10.0, 24.0), (from + 10.0, 80.0), (from - 200.0, 80.0)]), blob(&[(to + 4.0, -70.0), (to + 6.0, 20.0), (to - 24.0, 80.0), (to + 120.0, 80.0), (to + 120.0, -70.0)])]).soft(9.0).ragged(3.0).opacity(0.0);
        let mut layers = skin.pigment.clone();
        layers.push(white);
        skin.pigment(layers)
    };
    let wings = fans(plans::BLUE_DEMOISELLE_FORE, plans::BLUE_DEMOISELLE_HIND, 14, 1.2, (6.0, 4.4), (trim(patch(102.0, 352.0), 102.0, 352.0), trim(patch(118.0, 366.0), 118.0, 366.0)));
    let body = Body::new(536.0)
        .add(
            tube(
                &[(402.0, 536.0, 13.0), (430.0, 536.0, 15.0), (520.0, 537.0, 13.0), (740.0, 537.0, 14.0), (860.0, 537.0, 17.0), (910.0, 536.0, 14.0), (930.0, 535.0, 8.0), (946.0, 535.0, 6.0)],
                &[473.0, 580.0, 700.0, 750.0, 800.0, 850.0, 885.0, 912.0, 928.0],
                &[(402.0, 0x1c3ca0), (440.0, 0x1c58c8), (700.0, 0x1450c8), (880.0, 0x144cb8), (922.0, 0x102c5c), (929.0, 0xd0d8d8), (946.0, 0xb8c4c4)],
            )
            .ring(0x040c34, 1.0)
            .waist(0.02)
            .sides(0x0c1c78, 0.74)
            .shine(1.0),
        )
        .add(mirrored(536.0, &[(0.0, 368.0), (24.0, 370.0), (26.0, 392.0), (15.0, 412.0), (0.0, 416.0)], 9.0, 0x14306c).plates(9.0, 8.0, 0x020410, &[0x1c4498, 0x0c1c48, 0x3c74b0, 0x381828]))
        .add(
            mirrored(536.0, &[(0.0, 327.0), (13.0, 329.0), (29.0, 350.0), (22.0, 366.0), (0.0, 376.0)], 13.0, 0x1c50c4)
                .edge(0x103c6c)
                .rough(0.5, 0.45)
                .layers(vec![
                    layer(0x6098e8, vec![spot(550.0, 340.0, 6.0, 5.0), spot(525.0, 344.0, 5.0, 6.0)]).soft(5.0).ragged(3.0),
                    layer(0x040c30, vec![stroke(&[(536.0, 328.0, 0.8), (536.0, 364.0, 1.0)]), stroke(&[(526.0, 334.0, 0.7), (519.0, 352.0, 0.7), (530.0, 364.0, 0.7)]), stroke(&[(546.0, 334.0, 0.7), (553.0, 352.0, 0.7), (542.0, 364.0, 0.7)])]),
                ]),
        )
        .add(mirrored(536.0, &[(0.0, 304.0), (11.0, 306.0), (17.0, 322.0), (0.0, 330.0)], 8.0, 0x103868).plates(7.0, 6.0, 0x02040c, &[0x1c5c94, 0x0c2850, 0x3c8cb0]))
        .add(dome(536.0, 291.0, 27.0, 13.0, 0.0, 0x143c7c).rough(0.7, 0.6))
        .eyes(Eye { apart: 25.0, y: 296.0, radius: (13.5, 19.0), turn: -8.0, hex: 0x0c3444 }, |x, side, eye| {
            eye.edge(0x3c5c5c).layers(vec![
                layer(0x2c60c0, vec![spot(x + side * 1.0, 289.0, 7.0, 7.0)]).soft(5.0),
                layer(0xb8e0ec, vec![spot(x + side * 2.0, 287.0, 3.0, 3.5)]).soft(2.5),
                layer(0x3c7848, vec![spot(x - side * 3.0, 305.0, 6.0, 5.0)]).soft(5.0).opacity(0.7),
            ])
        });
    let under = Body::new(536.0)
        .legs(&[(20.0, 318.0), (68.0, 316.0)], 1.6, 1.0, 0x1c2c44)
        .legs(&[(68.0, 316.0), (50.0, 270.0), (52.0, 250.0)], 1.3, 0.7, 0x242c3c)
        .legs(&[(26.0, 380.0), (66.0, 412.0), (92.0, 438.0)], 1.5, 0.9, 0x142040);
    insect("blue-demoiselle", under, wings, body)
}

pub fn emerald() -> Insect {
    let green = |reach: f32, belly: f32| {
        skin(0x1c9054, 0x010a05)
            .pigment(vec![
                layer(0x38c070, vec![spot(130.0, 10.0, 100.0, 30.0)]).soft(34.0).wander(12.0),
                layer(0x28583c, vec![spot(reach * 0.6, belly * 0.5, 90.0, 24.0)]).soft(30.0).opacity(0.5),
                layer(0x445c74, vec![stroke(&[(100.0, belly + 14.0, 8.0), (reach * 0.55, belly + 10.0, 12.0), (reach - 40.0, 40.0, 14.0), (reach, -10.0, 16.0), (reach - 40.0, -46.0, 9.0)])]).soft(16.0).ragged(5.0),
                layer(0x5c5420, vec![blob(&[(-40.0, -40.0), (70.0, -40.0), (70.0, -10.0), (20.0, 6.0), (-40.0, 20.0)])]).soft(12.0).opacity(0.75),
            ])
            .cross(0.62, 0.42)
            .texture(0.3, 0.55, 0.3)
            .dusk(0.8)
    };
    let wings = fans(plans::EMERALD_DEMOISELLE_FORE, plans::EMERALD_DEMOISELLE_HIND, 12, 2.3, (6.0, 4.6), (green(440.0, 86.0), green(476.0, 108.0)));
    let body = Body::new(548.0)
        .add(
            tube(
                &[(380.0, 548.0, 14.0), (430.0, 548.0, 13.0), (560.0, 550.0, 11.0), (660.0, 554.0, 11.0), (730.0, 561.0, 13.0), (765.0, 563.0, 12.0), (802.0, 565.0, 7.0)],
                &[395.0, 428.0, 463.0, 500.0, 540.0, 585.0, 625.0, 670.0, 740.0, 765.0],
                &[(380.0, 0x147c98), (430.0, 0x14988c), (560.0, 0x149470), (740.0, 0x148458), (768.0, 0x1c6444), (802.0, 0x8c6048)],
            )
            .ring(0x04241c, 1.1)
            .waist(0.04)
            .sides(0x0c3c48, 0.74)
            .shine(0.9),
        )
        .add(mirrored(549.0, &[(0.0, 322.0), (22.0, 324.0), (26.0, 348.0), (28.0, 372.0), (16.0, 388.0), (0.0, 392.0)], 11.0, 0x5c5c50).plates(8.0, 8.0, 0x0c1410, &[0x9c8478, 0x5c7c74, 0x7c4840, 0xb8b4a4, 0x1c4438]))
        .add(mirrored(549.0, &[(0.0, 312.0), (17.0, 313.0), (22.0, 322.0), (14.0, 331.0), (0.0, 332.0)], 8.0, 0x1c6470).rough(0.7, 0.6))
        .add(dome(549.0, 298.0, 25.0, 19.0, 0.0, 0x145c2c).rough(0.7, 0.6).layers(vec![layer(0x3c1c14, vec![spot(549.0, 306.0, 7.0, 8.0)]).soft(3.0).ragged(2.0)]))
        .eyes(Eye { apart: 25.0, y: 302.0, radius: (13.0, 18.0), turn: 0.0, hex: 0x061408 }, |x, side, eye| {
            eye.edge(0x1c2c20).layers(vec![
                layer(0x3c9c1c, vec![spot(x - side * 5.0, 303.0, 7.0, 10.0)]).soft(5.0),
                layer(0xd0d850, vec![spot(x - side * 4.0, 304.0, 4.0, 5.0)]).soft(4.0),
            ])
        })
        .knobs(&[(281.0, 12.0, 6.0)], 0x2c6c68);
    insect("emerald-demoiselle", Body::new(549.0), wings, body)
}

pub fn cyan_jewelwing() -> Insect {
    let fore = skin(0x04060a, 0x102c3c)
        .pigment(vec![
            layer(0x4c7424, vec![blob(&[(-40.0, -10.0), (70.0, -4.0), (90.0, 8.0), (70.0, 40.0), (-40.0, 30.0)])]).soft(20.0),
            layer(0x141c70, vec![spot(310.0, -16.0, 50.0, 16.0)]).soft(18.0),
            layer(0x1c5890, vec![stroke(&[(-20.0, -10.0, 4.0), (80.0, -26.0, 5.0), (210.0, -34.0, 5.0), (340.0, -42.0, 4.0)])]).soft(4.0).opacity(0.8),
        ])
        .vein_pigment(vec![layer(0x2c7434, vec![spot(70.0, 14.0, 60.0, 30.0)]).soft(24.0), layer(0x0c1c60, vec![spot(270.0, 20.0, 120.0, 60.0)]).soft(40.0)])
        .cross(0.75, 0.45)
        .texture(0.35, 0.3, 0.4);
    let hind = skin(0x04060a, 0x10283c)
        .pigment(vec![
            layer(0x3c6820, vec![spot(40.0, 12.0, 50.0, 14.0)]).soft(14.0),
            layer(0x2468c8, vec![stroke(&[(-20.0, -4.0, 6.0), (100.0, -4.0, 5.5), (220.0, -8.0, 3.0)])]).soft(3.0),
            layer(0x141c5c, vec![spot(260.0, 10.0, 90.0, 20.0)]).soft(20.0),
        ])
        .vein_pigment(vec![layer(0x0c1850, vec![spot(250.0, 20.0, 120.0, 60.0)]).soft(40.0)])
        .cross(0.75, 0.45)
        .texture(0.35, 0.3, 0.4);
    let wings = fans(plans::CYAN_JEWELWING_FORE, plans::CYAN_JEWELWING_HIND, 11, 1.4, (7.0, 5.4), (fore, hind));
    let abdomen = tube(
        &[(425.0, 541.0, 9.0), (490.0, 541.0, 9.0), (560.0, 541.0, 11.0), (720.0, 541.0, 12.0), (900.0, 541.0, 14.0), (950.0, 541.0, 13.0), (978.0, 541.0, 6.0)],
        &[450.0, 490.0, 530.0, 570.0, 620.0, 662.0, 722.0, 792.0, 860.0, 918.0, 953.0],
        &[(425.0, 0x0c3c28), (490.0, 0x107c44), (560.0, 0x14a478), (600.0, 0x14b8a4), (740.0, 0x10c4c0), (945.0, 0x10b0b8), (958.0, 0x1c6064), (978.0, 0x142c34)],
    )
    .ring(0x04302c, 1.2)
    .waist(0.1)
    .shine(0.5)
    .segment(vec![layer(0x1c70c8, vec![spot(8.0, 20.0, 5.0, 14.0), spot(-4.0, 44.0, 4.0, 10.0)]).soft(8.0).ragged(7.0).opacity(0.45)]);
    let body = Body::new(541.0)
        .add(mirrored(541.0, &[(0.0, 402.0), (31.0, 404.0), (28.0, 424.0), (18.0, 440.0), (0.0, 444.0)], 10.0, 0x142420).plates(10.0, 8.0, 0x020606, &[0x1c5440, 0x0c1c20, 0x9c6c58, 0x14343c]))
        .add(
            mirrored(541.0, &[(0.0, 328.0), (24.0, 330.0), (33.0, 356.0), (34.0, 392.0), (30.0, 412.0), (0.0, 416.0)], 11.0, 0x0c1c48)
                .edge(0x0c2c2c)
                .layers(vec![
                    layer(0x2c50b0, vec![stroke(&[(511.0, 350.0, 0.8), (513.0, 382.0, 1.0), (522.0, 408.0, 1.0)]), stroke(&[(571.0, 350.0, 0.8), (569.0, 382.0, 1.0), (560.0, 408.0, 1.0)])]).soft(2.0),
                    layer(0x10d4e4, vec![blob(&[(541.0, 346.0), (554.0, 339.0), (565.0, 350.0), (567.0, 372.0), (558.0, 398.0), (541.0, 412.0), (524.0, 398.0), (515.0, 372.0), (517.0, 350.0), (528.0, 339.0)])]).soft(1.2),
                    layer(0x2464d8, vec![spot(524.0, 344.0, 7.0, 6.0), spot(558.0, 344.0, 7.0, 6.0)]).soft(5.0),
                    layer(0x083038, vec![stroke(&[(541.0, 342.0, 0.9), (541.0, 412.0, 1.0)]), stroke(&[(526.0, 338.0, 0.7), (541.0, 348.0, 0.9), (556.0, 338.0, 0.7)])]),
                ])
                .rough(0.12, 0.12),
        )
        .add(mirrored(541.0, &[(0.0, 298.0), (18.0, 302.0), (17.0, 318.0), (20.0, 330.0), (0.0, 336.0)], 9.0, 0x142420).plates(12.0, 6.0, 0x020404, &[0x3c2418, 0x1c6458, 0x0c1414]))
        .knobs(&[(313.0, 9.0, 5.0)], 0x5c8c1c)
        .eyes(Eye { apart: 40.0, y: 286.0, radius: (14.5, 17.0), turn: 0.0, hex: 0x08080c }, |x, side, eye| {
            eye.edge(0x24242c).layers(vec![layer(0xc8c8f0, vec![spot(x + side * 1.0, 284.0, 4.0, 6.0)]).soft(4.0), layer(0x383850, vec![spot(x, 285.0, 8.0, 11.0)]).soft(6.0).opacity(0.6)])
        })
        .add(
            mirrored(541.0, &[(0.0, 255.0), (14.0, 256.0), (24.0, 266.0), (28.0, 288.0), (31.0, 304.0), (14.0, 298.0), (0.0, 298.0)], 12.0, 0x149ca0)
                .edge(0x0c4438)
                .rough(0.6, 0.6)
                .layers(vec![
                    layer(0x6cb010, vec![stroke(&[(512.0, 302.0, 2.0), (522.0, 294.0, 2.5), (541.0, 296.0, 1.5), (560.0, 294.0, 2.5), (570.0, 302.0, 2.0)])]).soft(2.0),
                    layer(0x041418, vec![spot(531.0, 274.0, 4.0, 2.0), spot(551.0, 274.0, 4.0, 2.0), spot(541.0, 270.0, 3.0, 2.0), spot(533.0, 265.0, 7.0, 1.2)]).ragged(2.0),
                    layer(0x2c84d0, vec![spot(541.0, 262.0, 14.0, 4.0)]).soft(5.0),
                ]),
        );
    let under = Body::new(541.0)
        .legs(&[(30.0, 344.0), (66.0, 368.0), (100.0, 392.0)], 1.2, 0.7, 0x2c343c)
        .legs(&[(36.0, 370.0), (70.0, 420.0), (100.0, 470.0)], 1.3, 0.7, 0x24303c)
        .legs(&[(50.0, 298.0), (78.0, 292.0)], 1.0, 0.7, 0x1c2434)
        .add(abdomen);
    insect("cyan-jewelwing", under, wings, body)
}
