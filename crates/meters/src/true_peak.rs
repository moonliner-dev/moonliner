//! The highest level that a sound reaches between its samples.

/// The filter in Annex 2 of
/// [ITU-R BS.1770-5](https://www.itu.int/rec/R-REC-BS.1770-5-202311-I), which finds four
/// levels for every sample. The other two rows are these two, back to front.
const INTERPOLATION: [[f64; 12]; 2] = [
    [
        0.001_708_984_375,
        0.010_986_328_125,
        -0.019_653_320_312_5,
        0.033_203_125,
        -0.059_448_242_187_5,
        0.137_329_101_562_5,
        0.972_167_968_75,
        -0.102_294_921_875,
        0.047_607_421_875,
        -0.026_611_328_125,
        0.014_892_578_125,
        -0.008_300_781_25,
    ],
    [
        -0.029_174_804_687_5,
        0.029_296_875,
        -0.051_757_812_5,
        0.089_111_328_125,
        -0.166_503_906_25,
        0.465_087_890_625,
        0.779_785_156_25,
        -0.200_317_382_812_5,
        0.101_562_5,
        -0.058_227_539_062_5,
        0.033_081_054_687_5,
        -0.018_920_898_437_5,
    ],
];

/// Finds the highest level that either speaker reaches, in decibels, where 0 dB is full
/// level. Complete silence is negative infinity.
///
/// The sound that comes out of a speaker curves between the samples, so it can go higher
/// than any of them. A song that goes above 0 dB may distort when it is played or turned
/// into an MP3. A common limit is -1 dB.
///
/// The result can be up to 0.7 dB too low for sounds at the very top of what 48 kHz can
/// hold, and is closer for everything below.
#[must_use]
pub fn true_peak(audio: &[[f32; 2]]) -> f64 {
    let mut peak = 0.0_f64;
    for side in 0..2 {
        // The silence at the end lets the filter reach the last samples.
        let samples = audio.iter().map(|frame| f64::from(frame[side]));
        let mut recent = [0.0; 12];
        for sample in samples.chain([0.0; 11]) {
            recent.rotate_right(1);
            recent[0] = sample;
            for row in &INTERPOLATION {
                let forwards = row.iter().zip(&recent).map(|(a, b)| a * b);
                let backwards = row.iter().rev().zip(&recent).map(|(a, b)| a * b);
                peak = peak
                    .max(forwards.sum::<f64>().abs())
                    .max(backwards.sum::<f64>().abs());
            }
        }
    }
    20.0 * libm::log10(peak)
}
