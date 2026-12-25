//! Reading between two samples.

/// How much each of `N` points counts at a place between the two in the middle.
///
/// The value there is found with Lagrange interpolation: it is on the curve that goes through
/// all the points. More points are truer to high tones and take longer. See T. I. Laakso and
/// others, [*Splitting the unit delay*](https://doi.org/10.1109/79.482137).
pub(crate) struct Lagrange<const N: usize>([f64; N]);

impl<const N: usize> Lagrange<N> {
    /// Where the points are, if the one just before the place is at 0.
    const POINTS: [f64; N] = {
        let mut points = [0.0; N];
        let mut i = 0;
        while i < N {
            #[expect(clippy::cast_precision_loss, reason = "there are few points")]
            {
                points[i] = i as f64 - (N / 2 - 1) as f64;
            }
            i += 1;
        }
        points
    };

    /// One over the product of the distances from each point to the others.
    const SCALES: [f64; N] = {
        let mut scales = [1.0; N];
        let mut i = 0;
        while i < N {
            let mut other = 0;
            while other < N {
                if other != i {
                    scales[i] /= Self::POINTS[i] - Self::POINTS[other];
                }
                other += 1;
            }
            i += 1;
        }
        scales
    };

    /// A place by how far it is from the point before it to the one after it, from 0 to 1.
    pub(crate) fn new(way: f64) -> Self {
        let mut weights = Self::SCALES;
        for (i, weight) in weights.iter_mut().enumerate() {
            for (other, point) in Self::POINTS.iter().enumerate() {
                if other != i {
                    *weight *= way - point;
                }
            }
        }
        Self(weights)
    }

    /// The value at the place, on the curve through these points.
    pub(crate) fn read(&self, points: [f64; N]) -> f64 {
        let mut sum = 0.0;
        for (point, weight) in points.iter().zip(self.0) {
            sum += point * weight;
        }
        sum
    }
}
