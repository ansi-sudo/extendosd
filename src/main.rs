mod classes;
mod handlers;
mod helpers;
mod ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let display_path = std::env::args().nth(1).unwrap_or_else(|| "/dev/dri/card1".into());
    let mut display = helpers::init_display(&display_path)?;
    let (w, h) = (display.width(), display.height());
    let mut frame = vec![0u32; w * h];

    let mut draw = |display: &mut helpers::Display, contacts: &[classes::touch::Contact]| {
        ui::draw_touches(&mut ui::Canvas::new(&mut frame, w, h), contacts);
        if let Err(err) = display.present(&frame) {
            eprintln!("display: present failed: {err}");
        }
    };

    draw(&mut display, &[]);

    let mut bindings = handlers::build_bindings();
    let rotate_touch = display.rotated();

    // Run EVIOCGRAB "interrupts"
    helpers::run_event_loop(
        rotate_touch,
        |handler, event| handlers::handle_hardware_event(&mut bindings, handler, event),
        |contacts| draw(&mut display, contacts),
    )?;

    Ok(())
}
