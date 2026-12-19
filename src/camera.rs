//! The camera: it sends rays into the scene and works out their colors.
//!
//! The book first writes this code in `main.cc` and moves it into a class in §7.
//! Here it starts out in its final place, so you can skip that move.
//!
//! [`CameraConfig`] and [`Camera::render`] are provided. The EXERCISES are
//! [`Camera::new`], [`Camera::get_ray`], [`Camera::ray_color`] and
//! [`Camera::pixel_color`]. You will come back to each of them in later chapters.

use crate::color::Color;
use crate::hittable::Hittable;
use crate::image::Image;
use crate::interval::Interval;
use crate::random::random_f64;
use crate::ray::Ray;
use crate::sampling::{random_in_unit_disk, random_on_hemisphere, random_unit_vector};
use crate::vec3::{Point3, Vec3};

/// PROVIDED — the camera settings that a scene can choose.
///
/// Set what you need and take the rest from the defaults:
///
/// ```
/// use raytracer::CameraConfig;
///
/// let config = CameraConfig {
///     image_width: 800,
///     ..Default::default()
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct CameraConfig {
    /// Image width divided by image height.
    pub aspect_ratio: f64,
    /// Image width in pixels.
    pub image_width: u32,
    /// Number of random rays per pixel. Used from §8.2 on.
    pub samples_per_pixel: u32,
    /// Maximum number of times that light can bounce. Used from §9.2 on.
    pub max_depth: u32,
    /// Vertical field of view in degrees. Used from §12.1 on.
    pub vfov: f64,
    /// The point the camera looks from. Used from §12.2 on.
    pub lookfrom: Point3,
    /// The point the camera looks at. Used from §12.2 on.
    pub lookat: Point3,
    /// The direction that is "up" for the camera. Used from §12.2 on.
    pub vup: Vec3,
    /// Angle in degrees of the cone of rays through each pixel; 0 turns defocus blur
    /// off. Used from §13.2 on.
    pub defocus_angle: f64,
    /// Distance from `lookfrom` to the plane of perfect focus. Used from §13.2 on.
    pub focus_dist: f64,
}

impl Default for CameraConfig {
    /// Without changes, this is the fixed camera of the book's chapters 4 to 11.
    fn default() -> Self {
        Self {
            aspect_ratio: 16.0 / 9.0,
            image_width: 400,
            samples_per_pixel: 10,
            max_depth: 10,
            vfov: 90.0,
            lookfrom: Point3::ZERO,
            lookat: Point3::new(0.0, 0.0, -1.0),
            vup: Vec3::new(0.0, 1.0, 0.0),
            defocus_angle: 0.0,
            focus_dist: 10.0,
        }
    }
}

impl CameraConfig {
    /// The image height that follows from the width and aspect ratio; at least 1.
    pub fn image_height(&self) -> u32 {
        ((f64::from(self.image_width) / self.aspect_ratio) as u32).max(1)
    }
}

/// A camera that is ready to render.
///
/// Next to its settings, it stores what can be computed once for all rays.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub config: CameraConfig,
    /// Where the rays start.
    pub center: Point3,
    /// The center of the top left pixel, pixel (0, 0).
    pub pixel00_loc: Point3,
    /// The step from a pixel to its right neighbor.
    pub pixel_delta_u: Vec3,
    /// The step from a pixel to the one below it.
    pub pixel_delta_v: Vec3,
    /// The horizontal radius of the defocus disk. Zero until §13.2.
    pub defocus_disk_u: Vec3,
    /// The vertical radius of the defocus disk. Zero until §13.2.
    pub defocus_disk_v: Vec3,
}

impl Camera {
    /// Places the viewport in front of the camera and divides it into pixels.
    ///
    /// (This is the book's `initialize()`.)
    ///
    /// - §4.2: start with the fixed camera. It sits at the origin and looks along
    ///   `-z` at a viewport of height 2, at distance 1. Use the *actual* ratio of
    ///   `image_width` to `image_height` for the viewport width, because the height
    ///   was rounded to an integer. Remember that image rows count downwards.
    /// - §12.1: derive the viewport height from `vfov` (see `f64::to_radians`).
    /// - §12.2: use `lookfrom`, `lookat` and `vup` to compute the camera's basis
    ///   vectors `u`, `v`, `w`, and lay out the viewport along those.
    /// - §13.2: move the viewport to `focus_dist`, and compute the defocus disk.
    pub fn new(config: CameraConfig) -> Self {
        let image_width = f64::from(config.image_width);
        let image_height = f64::from(config.image_height());

        todo!("§4.2: Camera::new")

        // Compute these values, then replace the `todo!` by:
        //
        // Self {
        //     config,
        //     center,
        //     pixel00_loc,
        //     pixel_delta_u,
        //     pixel_delta_v,
        //     defocus_disk_u: Vec3::ZERO,
        //     defocus_disk_v: Vec3::ZERO,
        // }
    }

    /// PROVIDED — renders the scene, one pixel after the other.
    pub fn render(&self, world: &dyn Hittable) -> Image {
        let width = self.config.image_width;
        let height = self.config.image_height();
        let mut image = Image::new(width, height);

        for j in 0..height {
            eprint!("\rScanlines remaining: {:<6}", height - j);
            for i in 0..width {
                image.set(i, j, self.pixel_color(i, j, world));
            }
        }
        eprintln!("\rDone.{:<24}", "");

        image
    }

    /// The color of the pixel in column `i` and row `j`.
    ///
    /// This starts out with a single ray per pixel. In §8.2, change it to return the
    /// average over `samples_per_pixel` rays.
    pub fn pixel_color(&self, i: u32, j: u32, world: &dyn Hittable) -> Color {
        // TODO(§8.2)
        let ray = self.get_ray(i, j);
        Self::ray_color(&ray, self.config.max_depth, world)
    }

    /// A ray from the camera through the pixel in column `i` and row `j`.
    ///
    /// - §4.2: aim at the center of the pixel.
    /// - §8.2: aim at a random point in the square around the center, up to half a
    ///   pixel away in each direction.
    /// - §13.2: start at a random point on the defocus disk instead of `center`,
    ///   unless `defocus_angle` is zero.
    pub fn get_ray(&self, i: u32, j: u32) -> Ray {
        todo!("§4.2: Camera::get_ray")
    }

    /// The color of the light that arrives along `ray`. This is the heart of the
    /// ray tracer, and you will rewrite it several times.
    ///
    /// - §4.2: a vertical blend from white to blue, `Color::new(0.5, 0.7, 1.0)`.
    ///   This remains the color of the sky, for rays that hit nothing.
    /// - §5.2: red if `world.hit(..)` finds something. Let `t` range from 0 to
    ///   `f64::INFINITY`.
    /// - §6.1: show the normal as a color instead.
    /// - §9.1: bounce off in a random direction and return half of the light that
    ///   arrives from there.
    /// - §9.2: stop the recursion. There is no light left when `depth` reaches 0.
    /// - §9.3: ignore hits that are extremely close, to get rid of shadow acne.
    /// - §9.4: switch to a true Lambertian distribution.
    /// - §10.3: let `hit.material` decide how the ray scatters.
    pub fn ray_color(ray: &Ray, depth: u32, world: &dyn Hittable) -> Color {
        todo!("§4.2: Camera::ray_color")
    }
}
