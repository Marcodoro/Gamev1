# Minor Complications · operating room

- Match `src/stuff/ope.png` for proportions, silhouettes, gaps between pads and the low front view.
- Use grounded, chunky matte forms. Keep clinical imagery synthetic and non-graphic.
- Render 3D at 270 px high. Round width to the window aspect, e.g. 480×270 or 432×270.
- Nearest-neighbor sampling fills the window. No borders, MSAA, bloom, dithering or tone mapping.
- Concrete should read near `#5E5E5E` in light and `#2F2F2F` in corners. Roughness 0.94.
- PBR base colors are floor `#827E78`, wall `#A5978A`, skirting `#3F4241`.
- Pads read `#17191C` and `#22252A`. Keep the exported seams and steel supports.
- Teal drape and HUD accent `#2A695B`, shadow folds near `#163E35`.
- Cart `#7C8284` and `#9CA1A3`. Keep screens dark and matte.
- Two overhead `#FFF9EC` spot pools with crisp cast shadows. Cool `#CCD8E1` ambient fill.
- Front bounce `#CEDDE5`, dim film spill `#B5DAE4`. Avoid glossy highlights.
- Film is 64×48 nearest. Casing `#565C5E`, header `#4E5555`, black `#000000`, chalk `#FFFFFF`.
- Flat HUD `#17191C`, ink `#E7ECEA`, hover teal. Reserve amber `#C98B32` for later warnings.
- Corners 0 px. Spacing 4 / 8 / 12 / 16 / 24 px. Default Bevy font, 14 px now, three sizes maximum.
- Uppercase only. BACK, OVERVIEW, PREP TABLE, PATIENT, X-RAY. No decorative UI.
