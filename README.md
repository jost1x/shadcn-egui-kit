# shadcn-egui-kit

Librería personal de componentes Rust para `egui`, inspirada en el estilo Nova de shadcn/ui. Incluye temas claro, oscuro y del sistema, paletas con los colores oficiales de shadcn y la opción de cambiar cualquier token desde Rust.

Consulta el [checklist de componentes](COMPONENTS.md) para ver qué está implementado y qué falta.

## Galería Linux

Requiere Rust 1.95 o posterior, una sesión Wayland o X11 y un controlador compatible con `wgpu`. La galería guarda sus preferencias con `eframe::Storage`.

```sh
cargo run --locked -p gallery
```

El catálogo agrupa los componentes por función. Cada página muestra ejemplos interactivos de sus variantes o estados. Abre el catálogo desde el botón de la barra lateral. En ventanas estrechas se muestra como un cajón superpuesto. Abre **Theme settings** para cambiar el modo, las paletas y el radio en vivo.

En **Navigation & overlays → Sidebar** puedes probar los lados izquierdo y derecho, las variantes normal, flotante e inset, y los modos de colapso. La demo permite abrir el cajón, cambiar la dirección de lectura, arrastrar el borde para redimensionar y probar submenús, acciones e indicadores.

En **Gallery → Projects** puedes buscar y filtrar proyectos, ordenar y seleccionar filas, editar en un panel lateral y deshacer el archivado desde una notificación. La pantalla también muestra los estados de carga y de lista vacía.

Abre las acciones de una fila con clic derecho, con `Shift+F10` cuando tiene el foco o con el botón de tres puntos. La eliminación permanente requiere confirmación en un `AlertDialog`.

## Menús, paneles y tablas

- `DropdownMenu` devuelve la acción elegida. Acepta títulos, separadores, iconos, opciones marcadas y acciones deshabilitadas. Las flechas recorren las opciones disponibles y Escape devuelve el foco al botón.
- `Popover` muestra contenido interactivo junto a un control. `Sheet` usa un `SheetState` de la aplicación para abrir un panel modal desde cualquiera de los cuatro bordes. El cajón del Sidebar usa ese mismo componente.
- `Combobox` filtra mientras se escribe directamente en el campo. Mantiene la selección en la aplicación y admite selección múltiple con chips, grupos, opciones con icono y descripción, y búsqueda desde un botón con `show_popup`.
- `Toaster` administra la cola de notificaciones y devuelve las acciones activadas, como deshacer. Se dibuja después del contenido principal.
- `Table` recibe claves estables para las filas, una descripción de ordenamiento y, opcionalmente, un conjunto de filas seleccionadas. La aplicación ordena sus propios datos y dibuja las celdas. Usa `Empty`, `Skeleton` y `Progress` para las vistas vacías y de carga.

## Sidebar

`SidebarState` pertenece a la aplicación. Usa `Sidebar::show` antes de dibujar el panel central y renderiza las regiones `Header`, `Content` y `Footer` dentro de su closure. Solo `Content` hace scroll. Para la variante `Inset`, envuelve el contenido adyacente con `Sidebar::show_inset`.

El Sidebar anima el colapso, el cajón y los grupos desplegables. Usa `SidebarView::collapsible_submenu` para animar también un submenú. Las transiciones duran 300 ms por defecto. Puedes cambiar la duración con `Sidebar::animation_duration` o pasar cero para desactivarlas.

```rust
use shadcn_egui_kit::{
    Icon, Sidebar, SidebarCollapse, SidebarMenuItem, SidebarRegion, SidebarState,
    egui::{Id, Ui},
};

fn navigation(ui: &mut Ui, sidebar_state: &mut SidebarState, inbox: &mut bool) {
    let sidebar = Sidebar::new(Id::unique("navigation"))
        .collapsible(SidebarCollapse::Icon)
        .rail(true);
    sidebar.handle_shortcut(ui, sidebar_state);
    sidebar.trigger(ui, sidebar_state);
    sidebar.show(ui, sidebar_state, |ui, view, region| {
        if region == SidebarRegion::Content {
            let row = SidebarMenuItem::new("Inbox")
                .icon(Icon::Inbox)
                .active(*inbox)
                .show(ui, view);
            if row.button.clicked() {
                *inbox = true;
                if view.drawer {
                    ui.close_kind(shadcn_egui_kit::egui::UiKind::Modal);
                }
            }
        }
    });
}
```

## Uso en otro proyecto

Tras subir el workspace a tu repositorio privado y crear el tag `v0.1.0`, usa la URL SSH real. Tu entorno de Cargo debe tener acceso al repositorio.

```toml
[dependencies]
eframe = "0.38"
shadcn-egui-kit = { git = "ssh://git@github.com/USUARIO/shadcn-egui-kit.git", tag = "v0.1.0" }
```

Para desarrollo local puedes sustituir `git` y `tag` por `path = "../shadcn-ui-rust/crates/shadcn-egui-kit"`. La crate también se puede usar con una integración de egui distinta de eframe.

```rust
use shadcn_egui_kit::{BaseColor, Button, ColorTheme, Theme, Variant, egui};

fn setup(ctx: &egui::Context) {
    let mut theme = Theme::nova(BaseColor::Zinc, ColorTheme::Blue)
        .with_chart_color(ColorTheme::Violet)
        .with_radius(8);
    theme.dark.ring = egui::Color32::from_rgb(125, 180, 255);
    theme.apply(ctx, egui::ThemePreference::System);
}

fn controls(ui: &mut egui::Ui, saved: &mut bool) {
    if ui.add(Button::new("Guardar").variant(Variant::Outline)).clicked() {
        *saved = true;
    }
}
```

Aplica el tema al crear el contexto, antes de construir la interfaz. Si cambia la configuración, reaplica el tema antes del próximo pase de UI. Mantén el modo y la paleta como estado de tu aplicación. En modo sistema la alternativa es oscuro si Linux no informa una preferencia.

Los colores se resuelven por base, tema y paleta de gráficos. Como acento, `Neutral` conserva los colores de la base elegida. `Theme::default()` selecciona Nova Neutral con radio de 10 puntos lógicos. La compatibilidad con shadcn v4 cubre tokens y paletas. Puedes sobrescribir los campos de `Theme::light` y `Theme::dark` antes de llamar a `apply`. Comprueba el contraste de los pares que personalices.

## Campos de formulario

`FormField` está disponible en `main`. Asocia una etiqueta y mensajes de ayuda o error con el control. La aplicación decide cuándo hay un error y qué texto mostrar. El campo se puede deshabilitar con `.enabled(false)`.

```rust
use shadcn_egui_kit::{FormField, Input, egui};

fn email_field(ui: &mut egui::Ui, email: &mut String, error: Option<&str>) {
    FormField::new("Correo")
        .description("Usaremos este correo para enviarte las novedades.")
        .error(error)
        .show(ui, |ui| {
            ui.add(Input::unlabelled(email).placeholder("nombre@example.com"))
        });
}
```

Usa `Textarea::unlabelled` o `Select::unlabelled` cuando `FormField` proporcione la etiqueta. Las variantes `new` de cada control incluyen una etiqueta propia.

## Dónde hacer cambios

Para organizar widgets, usa `layout::Flex::row()` o `Flex::column()`. Por ejemplo, `Flex::row().gap(12.0).wrap(true).show(ui, |ui| { /* widgets */ })` deja 12 puntos entre controles y los pasa a la siguiente fila cuando falta espacio. `align_cross` y `align_main` alinean cada control dentro del espacio que egui le asigna.

- [Componentes](crates/shadcn-egui-kit/src/components): cada control tiene su módulo. Input y Textarea comparten `text_field.rs`, Checkbox y Switch comparten `boolean_control.rs`, y RadioGroup y Tabs comparten `choices.rs`.
- [Temas](crates/shadcn-egui-kit/src/theme): `mod.rs` aplica el tema, `tokens.rs` define los colores editables, `presets.rs` enumera las paletas disponibles y `color.rs` convierte los colores.
- [Paletas](crates/shadcn-egui-kit/src/palette): cada color tiene su propio archivo con los valores de claro y oscuro.
- [Galería](apps/gallery/src): `preferences.rs` maneja la configuración del tema, `sections.rs` contiene los ejemplos y `main.rs` abre la app y organiza la navegación.

## Verificación

Al clonar el repositorio, instala `pre-commit` y ejecuta `pre-commit install` para habilitar las comprobaciones de formato, diffs y mensajes de commit. Las reglas del repositorio están en [AGENTS.md](AGENTS.md).

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace
cargo test --locked -p shadcn-egui-kit --features snapshots
cargo doc --locked --workspace --no-deps
```

Las pruebas visuales usan Vulkan y prefieren un adaptador de software. En Linux, usa Mesa lavapipe para reproducir el entorno de CI.

## Créditos

Las tablas de color proceden del commit [c1ead5c9 de shadcn/ui](https://github.com/shadcn-ui/ui/tree/c1ead5c92572ce6e95dc7bb3221feaf2b3aa59a7). La tipografía es Geist y los iconos se basan en Lucide. Sus avisos están en [assets](crates/shadcn-egui-kit/assets).
