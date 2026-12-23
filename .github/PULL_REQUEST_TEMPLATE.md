## Resumen

Describe brevemente el cambio y el motivo.

## Checklist

- [ ] `npm run check` y `npm run build` pasan sin errores.
- [ ] `cd src-tauri && cargo check && cargo test` (o `--no-default-features` si no hay `libmpv`) pasan.
- [ ] No se añadieron etiquetas `<audio>` en el frontend (`src/`).
- [ ] No se añadió caché predictiva automática de audio en disco.
- [ ] Si se modificó `models.rs`, se actualizó `src/lib/types/index.ts`.
