# Ray Tracing in One Weekend: Rust template

A starting point for working through [_Ray Tracing in One Weekend_][book] (v4) in
Rust instead of C++.

Vectors, operators, random numbers, image files, the scenes and the types that
connect everything are already written. The ray tracing is not: those functions are
left blank for you to fill in as you read. The only dependency is
[rand](https://docs.rs/rand), for random numbers.

## Getting started

You need [Rust](https://rustup.rs) 1.85 or later.

```sh
cargo run    # writes the book's first image to images/main.ppm
```

If your image viewer does not open PPM files, try GIMP, an online PPM viewer, or an
editor extension. With ffmpeg, `ffmpeg -i images/main.ppm main.png` converts them.

## How to work with it

1. Read a chapter of the book.
2. Fill in the functions listed for it [below](#the-exercises). Each has a comment
   that says what it should do, and which sections of the book change it.
3. Run `cargo test`. It goes through the chapters in order and stops at the first one
   that is not finished. To check a single chapter, use for example
   `cargo test --test ch05_sphere`.
4. Render the chapter's scene, for example with `cargo run --example ch05_sphere`, and
   compare `images/ch05_sphere.ppm` to the book.

To see what is left to do:

```sh
grep -rnE 'todo!\(|TODO\(' src
```

There are two kinds of blanks:

- `todo!("§5.1: ...")` compiles, but panics when it is called.
- `// TODO(§8.2)` marks code that works, but only does what the book's earlier
  chapters need. You will improve it when you get to that section.

## The exercises

| Book | Write or change | In | Test and example | Book images |
|------|-----------------|----|------------------|-------------|
| §4.2 | `Camera::new`, `Camera::get_ray`, `Camera::ray_color` | `camera.rs` | `ch04_background` | 2 |
| §5.1 | `Sphere::hit` | `sphere.rs` | `ch05_sphere` | |
| §5.2 | `Camera::ray_color`: red sphere | `camera.rs` | `ch05_sphere` (example only) | 3 |
| §6.1 | `Sphere::hit`: normals; `Camera::ray_color`: show them | `sphere.rs`, `camera.rs` | `ch06_world`; example `ch05_sphere` | 4 |
| §6.2, §6.3 | `Sphere::hit`: simplify, respect `ray_t` | `sphere.rs` | `ch06_world` | |
| §6.4 | `HitRecord::new`: front and back faces | `hittable.rs` | `ch06_world` | |
| §6.5 | `HittableList::hit` | `hittable.rs` | `ch06_world` | 5 |
| §8.2 | `Camera::get_ray`, `Camera::pixel_color` | `camera.rs` | `ch08_antialiasing` | 6 |
| §9.1 | `random_unit_vector`, `random_on_hemisphere` | `sampling.rs` | `ch09_diffuse` | |
| §9.1 to §9.4 | `Camera::ray_color`: diffuse bounces | `camera.rs` | `ch09_diffuse` | 7 to 10 |
| §9.5 | `linear_to_gamma` | `color.rs` | `ch09_diffuse` | 12 |
| §10.3 | `Lambertian::scatter`; `Camera::ray_color`: use materials | `material.rs`, `camera.rs` | `ch10_metal` | |
| §10.4 to §10.6 | `reflect`, `Metal::scatter` | `optics.rs`, `material.rs` | `ch10_metal` | 13, 14 |
| §11 | `refract`, `reflectance`, `Dielectric::scatter` | `optics.rs`, `material.rs` | `ch11_dielectric` | 16 to 18 |
| §12 | `Camera::new`: field of view, position | `camera.rs` | `ch12_camera` | 20, 21 |
| §13.2 | `random_in_unit_disk`; `Camera::new`, `Camera::get_ray`: defocus | `sampling.rs`, `camera.rs` | `ch13_defocus_blur` | 22 |
| §14.1 | Nothing! Enjoy the result. | | `ch14_final_scene` (example only) | 23 |

The examples always use your current code. If you render `ch05_sphere` again after
chapter 9, the sphere will be gray instead of red.

A chapter's tests describe its final state, so some of them keep failing until you
reach the end of the chapter. In chapters 9 to 13, test names start with their section:
`s9_2_...` belongs to §9.2. The tests for earlier chapters should keep passing.

## What you can skip in the book

| Book | Provided in |
|------|-------------|
| §2 PPM output, progress indicator | `image.rs`, `Camera::render` |
| §3 `vec3`, `color`, `write_color` | `vec3.rs`, `color.rs` |
| §4.1 `ray` | `ray.rs` |
| §6.3, §6.5 `hittable`, `hit_record`, `hittable_list` (the types) | `hittable.rs` |
| §6.7 constants | Rust's standard library |
| §6.8 `interval` | `interval.rs` |
| §7 moving the camera into a class | `camera.rs` has that structure from the start |
| §8.1 random numbers | `random.rs` |
| §10.1, §10.2 `material` (the types) | `material.rs` |

These chapters are still worth reading, because the later ones build on them.

## From C++ to Rust

| Book | Here |
|------|------|
| `v.x()`, `r.origin()` | `v.x`, `ray.origin` |
| `dot(u, v)`, `cross(u, v)`, `unit_vector(v)` | `u.dot(v)`, `u.cross(v)`, `v.unit_vector()` |
| `vec3(0,0,0)`, `color(1,1,1)` | `Vec3::ZERO`, `Color::ONE` |
| `vec3::random(min, max)` | `Vec3::random_range(min, max)` |
| `random_double()`, `random_double(min, max)` | `random_f64()`, `random_f64_range(min, max)` |
| `infinity`, `pi` | `f64::INFINITY`, `std::f64::consts::PI` |
| `degrees_to_radians(x)`, `std::sqrt(x)`, `std::fmin(x, y)` | `x.to_radians()`, `x.sqrt()`, `x.min(y)` |
| `bool hit(r, ray_t, hit_record& rec)` | `fn hit(&self, ray, ray_t) -> Option<HitRecord>` |
| `bool scatter(r_in, rec, color&, ray&)` | `fn scatter(&self, ray_in, hit) -> Option<Scatter>` |
| `rec.set_face_normal(r, outward_normal)` | part of `HitRecord::new(ray, t, outward_normal, material)` |
| `shared_ptr<material>` | materials are small and `Copy`, so just pass them by value |
| `camera cam; cam.vfov = 20;` and `initialize()` | `Camera::new(CameraConfig { vfov: 20.0, ..Default::default() })` |

Rust does not convert between integers and floats implicitly. Use `f64::from(i)` for
the `u32` pixel coordinates, and write `2.0` instead of `2`.

## When you are done

- Delete the `#![allow(...)]` line in `src/lib.rs`, and see if the compiler finds
  anything that you left behind.
- Render the final scene in full quality, with the settings from the book.
- Build your own scene in `src/main.rs`.
- Use all of your CPU cores. Every pixel is independent, and scenes can already be
  shared between threads. The [rayon](https://docs.rs/rayon) crate makes it easy to
  turn the loop in `Camera::render` into a parallel one.
- Continue with [_Ray Tracing: The Next Week_](https://raytracing.github.io/books/RayTracingTheNextWeek.html).

## Credits

The algorithms, scenes and structure come from [_Ray Tracing in One Weekend_][book] by
Peter Shirley, Trevor David Black and Steve Hollasch.

[book]: https://raytracing.github.io/books/RayTracingInOneWeekend.html
