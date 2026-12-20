import * as PIXI from 'pixi.js';

export interface TileConfig {
  maxCmX: number;
  maxCmY: number;
}

// Real tile sizes, in cm.
const tileWidth = 19.6;  // 196 mm
const tileHeight = 29.7; // 297 mm
const grout = 0.6;       // 6 mm

const stepX = tileWidth + grout;
const stepY = tileHeight + grout;

// The floor is one repeating patch of a few tiles, each a little different,
// drawn once into a canvas: far cheaper than hundreds of vector rects, and
// it can carry texture. 10 px per cm keeps the patch a whole number of
// pixels (so it repeats without seams) and is about as fine as the map is
// ever rendered.
const pxPerCm = 10;
const patchCols = 4;
const patchRows = 3;

const tileColor = [0xd9, 0xd9, 0xff];
const groutColor = [0x9c, 0xa3, 0xaf];

// Small seeded PRNG, so the floor looks the same on every load.
function mulberry32(seed: number) {
  return () => {
    seed |= 0;
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function drawPatch(): HTMLCanvasElement {
  const width = Math.round(patchCols * stepX * pxPerCm);
  const height = Math.round(patchRows * stepY * pxPerCm);
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext('2d')!;
  const random = mulberry32(46);

  const image = ctx.createImageData(width, height);
  const data = image.data;

  const tileW = tileWidth * pxPerCm;
  const tileH = tileHeight * pxPerCm;
  const half = (grout / 2) * pxPerCm;
  const bevel = 1.6; // px of lit / shaded edge on each tile

  // Each tile's own shade (-1..1), and a soft diagonal cloud across it.
  const shades = Array.from({ length: patchCols * patchRows }, () => random() * 2 - 1);
  const clouds = Array.from({ length: patchCols * patchRows }, () => random() * Math.PI * 2);

  for (let y = 0; y < height; y++) {
    const row = Math.floor(y / (stepY * pxPerCm));
    const ty = y - row * stepY * pxPerCm - half; // y inside the tile
    for (let x = 0; x < width; x++) {
      const col = Math.floor(x / (stepX * pxPerCm));
      const tx = x - col * stepX * pxPerCm - half;
      const i = (y * width + x) * 4;
      const grain = random() * 2 - 1;

      if (tx < 0 || ty < 0 || tx >= tileW || ty >= tileH) {
        // Grout: rough and a bit darker than the flat fill.
        const g = grain * 10 - 4;
        data[i] = groutColor[0] + g;
        data[i + 1] = groutColor[1] + g;
        data[i + 2] = groutColor[2] + g;
      } else {
        const t = row * patchCols + col;
        // Fine speckle, a per-tile tone shift and a faint mottled glaze.
        const mottle = Math.sin(tx * 0.045 + clouds[t]) * Math.cos(ty * 0.03 - clouds[t]) * 4;
        let g = grain * 6 + shades[t] * 5 + mottle;
        // Occasional darker fleck.
        if (random() < 0.004) g -= 22;
        // Lit top-left edge, shaded bottom-right edge (the world is drawn
        // y-up, so canvas "bottom" ends up on top: shading still reads as
        // a raised tile either way).
        if (tx < bevel || ty < bevel) g += 10;
        else if (tx > tileW - bevel || ty > tileH - bevel) g -= 14;
        data[i] = tileColor[0] + g;
        data[i + 1] = tileColor[1] + g;
        data[i + 2] = tileColor[2] + g;
      }
      data[i + 3] = 255;
    }
  }

  ctx.putImageData(image, 0, 0);
  return canvas;
}

let patchTexture: PIXI.Texture | null = null;

function getPatchTexture(): PIXI.Texture {
  if (!patchTexture || patchTexture.destroyed) {
    patchTexture = PIXI.Texture.from({
      resource: drawPatch(),
      // Shown smaller than drawn: mipmaps keep the grout lines from aliasing.
      autoGenerateMipmaps: true,
      addressMode: 'repeat',
    });
  }
  return patchTexture;
}

export function createTileLayer(config: TileConfig): PIXI.TilingSprite {
  const { maxCmX, maxCmY } = config;

  const tileLayer = new PIXI.TilingSprite({
    texture: getPatchTexture(),
    width: maxCmX,
    height: maxCmY,
  });
  tileLayer.tileScale.set(1 / pxPerCm);

  return tileLayer;
}
