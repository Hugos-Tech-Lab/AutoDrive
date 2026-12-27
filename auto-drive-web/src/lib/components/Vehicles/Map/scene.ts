// Everything the map needs from Pixi, in one module that Map.svelte loads
// with a dynamic import: Pixi is large, and importing it statically made
// the router wait for it before it could even show the lab floor page.
import * as PIXI from "pixi.js";
import { Compass } from "./compass";
import { createPermanentRoom } from "./permanentRoom";
import { createBoundaries001 } from "./boundaries001";
import { createHardware001 } from "./hardware001";
import { createGridLayer } from "./uiGridLayer";

export { PIXI, createHardware001 };

export type SceneOptions = {
  widthPixels: number;
  heightPixels: number;
  pixelsPerMeter: number;
  bottomLeftXCm: number;
  bottomLeftYCm: number;
  resolution: number;
};

/** Builds the static room; cars go into the returned hardwareContainer. */
export async function createScene(options: SceneOptions) {
  const { widthPixels, heightPixels, pixelsPerMeter, bottomLeftXCm, bottomLeftYCm } = options;

  const app = new PIXI.Application();
  await app.init({
    width: widthPixels,
    height: heightPixels,
    background: "#ffffff",
    antialias: true,
    // Sharp at the size it's shown; CSS sizes the canvas and Map.svelte
    // follows that size with a ResizeObserver.
    resolution: options.resolution,
    autoDensity: false,
  });

  const worldContainer = new PIXI.Container();
  const scaleFactor = pixelsPerMeter / 100;

  worldContainer.x = -bottomLeftXCm * scaleFactor;
  worldContainer.y = heightPixels + bottomLeftYCm * scaleFactor;
  worldContainer.scale.set(scaleFactor, -scaleFactor);

  const hardwareContainer = new PIXI.Container();
  worldContainer.addChild(createPermanentRoom());
  worldContainer.addChild(createBoundaries001());
  worldContainer.addChild(hardwareContainer);
  app.stage.addChild(worldContainer);

  app.stage.addChild(
    createGridLayer({
      widthPixels,
      heightPixels,
      pixelsPerMeter,
      bottomLeftXCm,
      bottomLeftYCm,
      worldContainer,
    }),
  );

  const compass = new Compass();
  compass.position.set(50, heightPixels - 50);
  compass.scale.set(0.5);
  app.stage.addChild(compass);

  return { app, hardwareContainer };
}
