//! The tooltips of the inspector's controls, keyed by parameter path, and of
//! its groups, keyed by title. English resource values are checked against
//! `ControlHelp.swift`; a control without an entry has no tooltip.

use crate::i18n::Key;

/// A control's tooltip. A grain lane (`film_render.grain.rms_granularity.1`)
/// shares its array's.
/// Prep › Backlight, on a negative (`NegativeScanRows`; not in the Mac's
/// `ControlHelp` table).
pub fn scan_illuminant() -> &'static str {
    crate::i18n::text(Key::Help8c2407b6f77e69)
}

pub fn text(path: &str) -> Option<&'static str> {
    if path == crate::negative::SCAN_ILLUMINANT {
        return Some(scan_illuminant());
    }
    let lookup = |p: &str| PATHS.iter().find(|(key, _)| *key == p).map(|(_, key)| crate::i18n::text(*key));
    lookup(path).or_else(|| crate::state::grain_lane(path).and_then(|(field, _)| lookup(&format!("film_render.grain.{field}"))))
}

pub fn group(title: &str) -> Option<&'static str> {
    GROUPS.iter().find(|(key, _)| *key == title).map(|(_, key)| crate::i18n::text(*key))
}

pub fn film() -> &'static str { crate::i18n::text(Key::Help743728dffae6a3) }
pub fn paper() -> &'static str { crate::i18n::text(Key::Help79f8b3187bdced) }
/// The paper lock, under the photograph and in the paper tray's foot: open, then closed.
pub fn paper_lock() -> &'static str { crate::i18n::text(Key::Helpfad5ba1bedded3) }
pub fn paper_kept() -> &'static str { crate::i18n::text(Key::Help779fbbbe2391f7) }

const PATHS: &[(&str, Key)] = &[
    // Prep: white balance and brightness
    ("io.raw_white_balance.mode", Key::Help01002a0e5fb87e),
    ("io.raw_white_balance.temperature", Key::Help8cbde077b3b9bb),
    ("io.raw_white_balance.tint", Key::Helpe0febac9d948b0),
    ("camera.auto_exposure_method", Key::Help27e31d01e043b0),
    // Prep: tone, colour, detail. Applied to the scene before the film.
    ("prep.highlights", Key::Help295801a6941596),
    ("prep.shadows", Key::Help6bb3fa95a6c6c5),
    ("prep.contrast", Key::Helpb6257291055deb),
    ("prep.lift", Key::Helpafcb838bbb579d),
    ("prep.gain", Key::Helpe5abd3d52eb055),
    ("prep.color_boost", Key::Helpf382b75b74fb46),
    ("prep.saturation", Key::Helpa20bc0457e7cb4),
    ("prep.midtone_detail", Key::Help830a6d0b55c5dc),
    // Prep: how the file is read
    ("io.input_interpretation.linear", Key::Help730106ab2f8d4b),
    ("io.input_color_space", Key::Helpc07e6d0329401e),
    ("io.input_cctf_decoding", Key::Help3d6bbf13177b26),
    // Lab: camera
    ("camera.exposure_compensation_ev", Key::Help9a3f92b82dcaac),
    ("camera.film_format_mm", Key::Help13ea926bd92dac),
    ("camera.lens_blur_um", Key::Helpede8ae65fe2935),
    // Lens Diffusion
    ("camera.diffusion_filter.filter_family", Key::Help49c063c93b4896),
    ("camera.diffusion_filter.strength", Key::Helpc1d35844283af5),
    ("camera.diffusion_filter.spatial_scale", Key::Help731ba9088dae8b),
    ("camera.diffusion_filter.halo_warmth", Key::Help44abc428eaa3af),
    ("camera.diffusion_filter.core_intensity", Key::Helpab395ccabd7d0d),
    ("camera.diffusion_filter.halo_intensity", Key::Help6d8fa00d678f21),
    ("camera.diffusion_filter.bloom_intensity", Key::Helpa691809d6667d2),
    ("camera.diffusion_filter.halo_size", Key::Helpea2d59b5cc53ca),
    ("camera.diffusion_filter.bloom_size", Key::Helpc97e60a5d56869),
    // Film Curves
    ("film_render.density_curves_morph.gamma_factor", Key::Helpc8e561b7530d07),
    ("film_render.density_curves_morph.gamma_factor_fast", Key::Helpf06da9cabb9306),
    ("film_render.density_curves_morph.gamma_factor_slow", Key::Help5aa67fb94e1686),
    ("film_render.density_curves_morph.gamma_factor_red", Key::Help53c46870c7add3),
    ("film_render.density_curves_morph.gamma_factor_green", Key::Help524f9071ce730c),
    ("film_render.density_curves_morph.gamma_factor_blue", Key::Help90266cffe2dbe1),
    ("film_render.density_curves_morph.developer_exhaustion", Key::Helpa7b6c9d43d10ae),
    // Grain
    ("film_render.grain.rms_granularity", Key::Helpfd5f507739bda1),
    ("film_render.grain.uniformity", Key::Helpdb399014fa8d4d),
    ("film_render.grain.particle_scale_sublayers", Key::Help658a1ad753b627),
    ("film_render.grain.blur_dye_clouds_um", Key::Help73b2d72d388817),
    ("film_render.grain.blur", Key::Helpa38485961c06ea),
    ("film_render.grain.mult_usm_amount", Key::Help4f7455e3459959),
    ("film_render.grain.mult_usm_sigma", Key::Helpe5ab10fb406007),
    ("film_render.grain.micro_structure.0", Key::Helpe7098078058428),
    ("film_render.grain.micro_structure.1", Key::Help52bc503a99e0d0),
    // Halation
    ("film_render.halation.halation_amount", Key::Help9376247e159804),
    ("film_render.halation.halation_spatial_scale", Key::Help33c144dfdc52cf),
    ("film_render.halation.scatter_amount", Key::Helpb23dee13138ad8),
    ("film_render.halation.scatter_spatial_scale", Key::Help903ad041b9719c),
    ("film_render.halation.halation_n_bounces", Key::Helpbd55c645310634),
    ("film_render.halation.halation_bounce_decay", Key::Helpbd923fa7bc7338),
    // DIR Couplers
    ("film_render.dir_couplers.amount", Key::Helpd6b1dfc1f75341),
    ("film_render.dir_couplers.diffusion_size_um", Key::Help570b07d8c0ef55),
    ("film_render.dir_couplers.diffusion_tail_um", Key::Helpb08b35546c178a),
    ("film_render.dir_couplers.diffusion_tail_weight", Key::Help89007285a2b4d2),
    // Film Base
    ("film_render.base.scale", Key::Help506153adb1a03f),
    ("film_render.base.tilt", Key::Help5f663a6b4665ac),
    ("film_render.base.cyan", Key::Help587ec811c0a17a),
    ("film_render.base.magenta", Key::Help1d1ec837c6a772),
    ("film_render.base.yellow", Key::Help58fe34055c4b6e),
    // Enlarger
    ("enlarger.print_exposure", Key::Helpd90e82c7818bad),
    ("enlarger.m_filter_shift", Key::Help07ab75b9ad4d54),
    ("enlarger.y_filter_shift", Key::Helpdf4752f22e14a2),
    ("enlarger.print_exposure_compensation", Key::Help7141c4306a1b69),
    ("enlarger.preflash_exposure", Key::Helpa9b3f3abdbf06c),
    ("enlarger.preflash_m_filter_shift", Key::Helpe5a4f1411e8707),
    ("enlarger.preflash_y_filter_shift", Key::Helpc0799f91e17b33),
    // Print Curves
    ("print_render.density_curves_morph.gamma_factor", Key::Help59a98d2fa1f7a0),
    ("print_render.density_curves_morph.gamma_factor_fast", Key::Help555bed4f0113c4),
    ("print_render.density_curves_morph.gamma_factor_slow", Key::Help8348fd9162811c),
    ("print_render.density_curves_morph.gamma_factor_red", Key::Helpc67515252246d0),
    ("print_render.density_curves_morph.gamma_factor_green", Key::Help3f0454260ccb69),
    ("print_render.density_curves_morph.gamma_factor_blue", Key::Help1dbe84bf1261f6),
    ("print_render.density_curves_morph.developer_exhaustion", Key::Helpe74788b7933a90),
    // Print Base
    ("print_render.base.scale", Key::Helpa0611fc4ce37af),
    ("print_render.base.cyan", Key::Help474124b08199eb),
    ("print_render.base.magenta", Key::Help8612245c161410),
    ("print_render.base.yellow", Key::Helpd95b53c47d3ad7),
    // Glare
    ("print_render.glare.percent", Key::Help51fedff6271762),
    ("print_render.glare.roughness", Key::Help03eb13324eaaaa),
    ("print_render.glare.blur", Key::Helpc3306c357772a5),
    // Scanner
    ("scanner.lens_blur", Key::Helpff10fd650d47bc),
    ("scanner.chroma_noise_reduction", Key::Help6c0ed8adc94ebc),
    ("scanner.unsharp_mask.0", Key::Helpbcc6a9040f55be),
    ("scanner.unsharp_mask.1", Key::Help38b19429d98043),
    ("scanner.white_correction", Key::Help240554f7acf227),
    ("scanner.white_level", Key::Help1ac7394c9af5e3),
    ("scanner.black_correction", Key::Help7330ee464ae7da),
    ("scanner.black_level", Key::Help8cc2a7362ac1de),
    // Color Management
    ("io.output_gamut_compress.algorithm", Key::Help4d0b73dff5fb90),
    ("io.input_gamut_compress.algorithm", Key::Help148eec39774ea8),
    ("settings.use_cat16", Key::Help35fb89e39b5954),
    ("settings.rgb_to_raw_method", Key::Helpdfafae8fdf4624),
];

const GROUPS: &[(&str, Key)] = &[
    ("Lens Diffusion", Key::Help9718ffc917ebb4),
    ("Color Filter", Key::Help2fcc03153f74ac),
    ("Film Curves", Key::Help67a130aed2cad3),
    ("Grain", Key::Helpaefd237787f546),
    ("Halation", Key::Helpf5c6ae25e4624d),
    ("DIR Couplers", Key::Help2b237183bf4f9b),
    ("Film Base", Key::Help42a05e5a533706),
    ("Enlarger", Key::Help17a2ca9ea531dc),
    ("Print Curves", Key::Help115379c2f2b04b),
    ("Print Base", Key::Help4cb01f02b6797f),
    ("Glare", Key::Helpdb04a84b588ac2),
    ("Scanner", Key::Help2286e59c3283a1),
    ("Color Management", Key::Help36c5e3bca46741),
    ("Input Colour", Key::Helpf6476941c8d04a),
    ("Output", Key::Help20694dac9661f2),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{ADJUSTMENT_GROUPS, Adjustment, PREP_COLOR, PREP_DETAIL, PREP_TONE};

    /// The `"key": "text"` pairs of a Swift dictionary literal.
    fn swift_pairs(source: &str, name: &str) -> Vec<(String, String)> {
        let start = source.find(&format!("static let {name}")).unwrap();
        let body = &source[start..source[start..].find("\n    ]").unwrap() + start];
        body.lines()
            .filter_map(|line| {
                let line = line.trim().trim_end_matches(',');
                let (key, text) = line.strip_prefix('"')?.split_once("\": \"")?;
                Some((key.to_string(), text.strip_suffix('"')?.to_string()))
            })
            .collect()
    }

    /// The same texts as the macOS app, so the two can't drift.
    #[test]
    fn the_texts_are_the_macs() {
        let swift = include_str!("../../macos/Sources/NegsApp/ControlHelp.swift");
        let own = |table: &[(&str, Key)]| table.iter().map(|(k, v)| (k.to_string(), crate::i18n::Language::English.text(*v).to_string())).collect::<Vec<_>>();
        assert_eq!(swift_pairs(swift, "paths"), own(PATHS));
        assert_eq!(swift_pairs(swift, "groups"), own(GROUPS));
        // The Mac keeps the paper with a lock by "printed on"; here it's
        // still the Settings toggle, so only the clause before "unless" is shared.
        let film = crate::i18n::Language::English.text(Key::Help743728dffae6a3);
        let full_paper = crate::i18n::Language::English.text(Key::Help79f8b3187bdced);
        let paper = full_paper.split(", unless").next().unwrap();
        assert!(swift.contains(&format!("static let film = \"{film}\"")) && swift.contains(&format!("static let paper = \"{paper}, unless ")));
        assert!(swift.contains(&format!("static let paperLock = \"{}\"", crate::i18n::Language::English.text(Key::Helpfad5ba1bedded3))) && swift.contains(&format!("static let paperKept = \"{}\"", crate::i18n::Language::English.text(Key::Help779fbbbe2391f7))));
    }

    /// Every inspector control and group explains itself (`ControlHelpTests`).
    #[test]
    fn every_control_and_group_has_a_tooltip() {
        let controls = ADJUSTMENT_GROUPS.iter().flat_map(|g| g.controls.iter()).chain(PREP_TONE).chain(PREP_COLOR).chain(PREP_DETAIL);
        let mut missing: Vec<&str> = vec![];
        for control in controls {
            match control {
                Adjustment::BalancePrint { help, .. } | Adjustment::FilterLink { help } => assert!(!help.is_empty()),
                other if text(other.path()).is_none() => missing.push(other.path()),
                _ => {}
            }
        }
        for path in [
            "io.raw_white_balance.mode", "io.raw_white_balance.temperature", "io.raw_white_balance.tint", "camera.auto_exposure_method",
            "camera.exposure_compensation_ev", "camera.film_format_mm", "camera.lens_blur_um", "io.input_color_space",
            "io.input_cctf_decoding", "io.input_interpretation.linear",
        ] {
            if text(path).is_none() {
                missing.push(path);
            }
        }
        assert_eq!(missing, Vec::<&str>::new(), "Controls without a tooltip");
        for title in ADJUSTMENT_GROUPS.iter().map(|g| g.title).chain(["Input Colour", "Output"]) {
            assert!(group(title).is_some(), "{title}");
        }
        assert_eq!(text("film_render.grain.uniformity.2"), text("film_render.grain.uniformity"));
    }
}
