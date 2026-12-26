use crate::backend::scene::Scene;
use std::sync::Arc;
use smithay::{
    backend::winit::{self, WinitEvent},
    backend::renderer::{gles::GlesRenderer, Renderer, Frame},
    backend::renderer::damage::OutputDamageTracker,
    backend::renderer::element::texture::TextureRenderElement,
    backend::renderer::element::solid::SolidColorRenderElement,
    backend::renderer::Color32F,
    backend::renderer::element::{Kind, Id},
    backend::allocator::Fourcc,
    backend::renderer::ImportMem,
    desktop::space::render_output as space_render_output,
    desktop::space::{space_render_elements, SpaceRenderElements},
    backend::renderer::element::Wrap,
    backend::renderer::element::surface::WaylandSurfaceRenderElement,
    output::{Output, PhysicalProperties, Mode, Subpixel},
    reexports::calloop::EventLoop,
    reexports::wayland_server::{Display, ListeningSocket, backend::{ClientData, ClientId, DisconnectReason}},
    utils::{Rectangle, Transform, Point, Physical},
    wayland::compositor::CompositorClientState,
};
use crate::shell::taskbar::generate_taskbar_texture;
use crate::shell::titlebar::{generate_titlebar_texture, titlebar_button_rects};
use crate::compositor::TitlebarButton;
use image::GenericImageView;
use std::collections::HashMap;
use smithay::reexports::wayland_server::Resource;
use tracing::{info, warn};

use crate::compositor::{KydeCompositor, KydeClientState};
use crate::input::process_input_event;

pub fn run_winit(mut comp: KydeCompositor, mut display: Display<KydeCompositor>, mut event_loop: EventLoop<KydeCompositor>, accent_color_hex: String) {
    info!("Starting KydeShell with winit backend (windowed mode)...");

    let (mut backend, winit_source) = match winit::init::<GlesRenderer>() {
        Ok(ret) => ret,
        Err(err) => {
            warn!("Failed to initialize winit backend: {}", err);
            return;
        }
    };

    info!("Winit window created — KydeShell running in windowed mode");

    let listener = ListeningSocket::bind_auto("wayland", 1..32)
        .expect("Failed to bind wayland listening socket");
    let socket_name = listener.socket_name().unwrap().to_string_lossy().to_string();
    std::env::set_var("WAYLAND_DISPLAY", &socket_name);
    info!("Wayland socket bound: {}  (set WAYLAND_DISPLAY={} to connect a client)", socket_name, socket_name);

    let mut display_handle = display.handle();

    let initial_size = backend.window_size();

    let output = Output::new(
        "KYDE-1".to_string(),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "KydeOS".into(),
            model: "KydeShell winit output".into(),
        },
    );
    let mode = Mode {
        size: (initial_size.w, initial_size.h).into(),
        refresh: 60_000,
    };
    output.change_current_state(Some(mode), Some(Transform::Flipped180), None, Some((0, 0).into()));
    output.set_preferred(mode);
    let _output_global = output.create_global::<KydeCompositor>(&display_handle);

    comp.space.map_output(&output, (0, 0));
    let mut damage_tracker = OutputDamageTracker::from_output(&output);

    let mut scene = Scene::new(backend.renderer(), &accent_color_hex, initial_size);

    let handle = event_loop.handle();
    handle
        .insert_source(winit_source, move |event, _, state| {
            match event {
                WinitEvent::Resized { size, .. } => {
                    info!("Window resized: {:?}", size);
                }
                WinitEvent::CloseRequested => {
                    info!("Close requested — stopping KydeShell");
                    state.stop();
                }
                WinitEvent::Input(event) => {
                    process_input_event(state, event);
                }
                _ => {}
            }
        })
        .expect("Failed to insert winit event source");

    info!("Entering KydeShell event loop...");
    loop {
        if !comp.running {
            break;
        }

        if let Some(stream) = listener.accept().unwrap_or(None) {
            info!("New Wayland client connected: {:?}", stream);
            let _ = display_handle.insert_client(stream, Arc::new(KydeClientState::default()));
        }

        let size = backend.window_size();
        if let Ok((renderer, mut fb)) = backend.bind() {
            let all_elements = scene.elements(renderer, &mut comp, &output, size);

            let render_result = damage_tracker.render_output(
                renderer,
                &mut fb,
                0,
                &all_elements,
                [0.08, 0.08, 0.08, 1.0],
            );

            if render_result.is_err() {
                warn!("render_output failed");
            }

            comp.space.elements().for_each(|window| {
                window.send_frame(&output, comp.start_time.elapsed(), Some(std::time::Duration::ZERO), |_, _| Some(output.clone()));
            });
        }

        let _ = backend.submit(None);

        comp.space.refresh();
        let _ = display.dispatch_clients(&mut comp);
        let _ = display.flush_clients();

        if let Err(e) = event_loop.dispatch(std::time::Duration::from_millis(16), &mut comp) {
            warn!("Event loop error: {}", e);
            break;
        }
    }

    info!("KydeShell winit backend stopped");
}
