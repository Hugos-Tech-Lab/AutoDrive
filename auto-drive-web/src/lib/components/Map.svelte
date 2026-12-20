<script lang="ts" module>
  export type MapSignal = "connecting" | "live" | "lost";
  /** A car's place on the floor: x, y in cm from the room origin, rotation in radians. */
  export type CarPose = {
    number_plate: string;
    x: number;
    y: number;
    rotation: number;
  };
</script>

<script lang="ts">
  import { onMount, untrack } from "svelte";
  import * as PIXI from "pixi.js";
  import { Compass } from "./Vehicles/Map/compass";
  import { createPermanentRoom } from "./Vehicles/Map/permanentRoom";
  import { createBoundaries001 } from "./Vehicles/Map/boundaries001";
  import { createHardware001 } from "./Vehicles/Map/hardware001";
  import { createGridLayer } from "./Vehicles/Map/uiGridLayer";
  import { endpointRoot } from "../../endpoint";

  /**
   * One vehicle's position as the cloud streams it:
   *   SSE /vehicle/position?number_plate=<plate>
   *     -> event "position": Position | null (null: the edge has no fix for it)
   * Mirrors auto-drive-edge-protocol's Position.
   */
  type Position = {
    number_plate: string;
    x_mm: number;
    y_mm: number;
    heading_degrees: number;
    time_since_month_start_ms: number;
  };

  function toPose(p: Position): CarPose {
    return {
      number_plate: p.number_plate,
      x: p.x_mm / 10,
      y: p.y_mm / 10,
      rotation: (p.heading_degrees * Math.PI) / 180,
    };
  }

  // `plates` are the vehicles to follow: one position stream each.
  // The live state is bindable, so a page can show it next to the map.
  // Clicking a car sets `selected` to its plate; clicking the floor clears it.
  let {
    plates = [],
    signal = $bindable<MapSignal>("connecting"),
    carsOnMap = $bindable(0),
    poses = $bindable<Record<string, CarPose>>({}),
    selected = $bindable<string | null>(null),
  }: {
    plates?: string[];
    signal?: MapSignal;
    carsOnMap?: number;
    poses?: Record<string, CarPose>;
    selected?: string | null;
  } = $props();

  type CarSprite = { body: PIXI.Container; ring: PIXI.Graphics };
  // Plain (not $state): Pixi objects and EventSources must not be proxied.
  const cars = new Map<string, CarSprite>();
  const feeds = new Map<string, EventSource>();
  let hardwareContainer: PIXI.Container | null = null;

  // Set once Pixi is ready, so the feeds only open when cars can be drawn.
  let ready = $state(false);
  // How each vehicle's stream is doing; together they make `signal`.
  let feedSignals = $state<Record<string, MapSignal>>({});

  // Red square around the selected car, in cm (the car is about 21 x 14 cm).
  function createRing() {
    const ring = new PIXI.Graphics();
    ring.rect(-17, -17, 34, 34);
    ring.stroke({ color: 0xff3c3c, width: 2.5 });
    ring.visible = false;
    return ring;
  }

  $effect(() => {
    for (const [plate, car] of cars) car.ring.visible = plate === selected;
  });

  // Live if any vehicle's stream is live; lost only if every one gave up.
  $effect(() => {
    const states = Object.values(feedSignals);
    signal = states.some((s) => s === "live")
      ? "live"
      : states.length > 0 && states.every((s) => s === "lost")
        ? "lost"
        : "connecting";
  });

  function addCar(plate: string): CarSprite {
    const body = createHardware001();
    const ring = createRing();
    ring.visible = plate === selected;
    body.addChild(ring);

    // A generous square to click, bigger than the car itself.
    body.eventMode = "static";
    body.cursor = "pointer";
    body.hitArea = new PIXI.Rectangle(-20, -20, 40, 40);
    body.on("pointertap", (e) => {
      e.stopPropagation();
      selected = plate;
    });

    hardwareContainer?.addChild(body);
    const car = { body, ring };
    cars.set(plate, car);
    return car;
  }

  function placeCar(pose: CarPose) {
    const { body } = cars.get(pose.number_plate) ?? addCar(pose.number_plate);
    body.x = pose.x;
    body.y = pose.y;
    // Headings are math angles: 0 along +x, counter-clockwise (the world is
    // y-up). The car is drawn facing +y, so turn it back a quarter.
    body.rotation = pose.rotation - Math.PI / 2;
    poses = { ...poses, [pose.number_plate]: pose };
    carsOnMap = cars.size;
  }

  function removeCar(plate: string) {
    const car = cars.get(plate);
    if (car) {
      hardwareContainer?.removeChild(car.body);
      car.body.destroy({ children: true });
      cars.delete(plate);
    }
    if (plate in poses) {
      const { [plate]: _gone, ...rest } = poses;
      poses = rest;
    }
    carsOnMap = cars.size;
  }

  function openFeed(plate: string) {
    const source = new EventSource(
      `${endpointRoot()}/vehicle/position?number_plate=${encodeURIComponent(plate)}`,
    );
    feeds.set(plate, source);
    feedSignals[plate] = "connecting";

    source.onopen = () => (feedSignals[plate] = "live");
    source.onerror = () => {
      // EventSource retries on its own unless the server refused outright
      // (e.g. 404: the cloud no longer knows this plate).
      feedSignals[plate] =
        source.readyState === EventSource.CLOSED ? "lost" : "connecting";
    };
    source.addEventListener("position", (event) => {
      feedSignals[plate] = "live";
      try {
        const position = JSON.parse((event as MessageEvent<string>).data) as Position | null;
        if (position) placeCar(toPose({ ...position, number_plate: plate }));
        else removeCar(plate);
      } catch (err) {
        console.error(`Failed to parse position for ${plate}`, err);
      }
    });
  }

  function closeFeed(plate: string) {
    feeds.get(plate)?.close();
    feeds.delete(plate);
    delete feedSignals[plate];
    removeCar(plate);
  }

  // Follow the plate list: open a stream for each new vehicle, close the
  // streams (and drop the cars) of ones that left.
  $effect(() => {
    if (!ready) return;
    const wanted = new Set(plates);
    untrack(() => {
      for (const plate of [...feeds.keys()]) {
        if (!wanted.has(plate)) closeFeed(plate);
      }
      for (const plate of wanted) {
        if (!feeds.has(plate)) openFeed(plate);
      }
    });
  });

  // Size of the drawing in CSS pixels; the canvas scales to fit its box.
  const widthPixels = 800;
  const heightPixels = 533;

  // Which part of the room is shown, and how big.
  const pixelsPerMeter = 266;
  const bottomLeftXCm = 270;
  const bottomLeftYCm = 100;

  let container: HTMLDivElement;

  // Render resolution that gives one canvas pixel per device pixel at the
  // map's on-screen width. The drawing stays widthPixels wide in its own
  // units; only how finely it is rendered changes. Rounded up to quarter
  // steps so small layout changes don't re-render the text, and capped so a
  // huge window can't ask for an enormous canvas.
  function resolutionFor(cssWidth: number) {
    const exact = (cssWidth / widthPixels) * (window.devicePixelRatio || 1);
    return Math.min(4, Math.max(1, Math.ceil(exact * 4) / 4));
  }

  onMount(() => {
    let destroyed = false;
    let resizeObserver: ResizeObserver | null = null;
    const app = new PIXI.Application();

    (async () => {
      await app.init({
        width: widthPixels,
        height: heightPixels,
        background: "#ffffff",
        antialias: true,
        // Sharp at the size it's shown; CSS sizes the canvas (see .screen
        // canvas), and the observer below follows that size.
        resolution: resolutionFor(container.clientWidth),
        autoDensity: false,
      });

      // Left the page while Pixi was starting up.
      if (destroyed) {
        app.destroy(true, { children: true });
        return;
      }

      container.appendChild(app.canvas);

      resizeObserver = new ResizeObserver(([entry]) => {
        const resolution = resolutionFor(entry.contentRect.width);
        if (resolution !== app.renderer.resolution) {
          app.renderer.resize(widthPixels, heightPixels, resolution);
        }
      });
      resizeObserver.observe(container);

      const worldContainer = new PIXI.Container();
      const scaleFactor = pixelsPerMeter / 100;

      worldContainer.x = -bottomLeftXCm * scaleFactor;
      worldContainer.y = heightPixels + bottomLeftYCm * scaleFactor;
      worldContainer.scale.set(scaleFactor, -scaleFactor);

      hardwareContainer = new PIXI.Container();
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

      // Clicking the floor (anything but a car) clears the selection.
      app.stage.eventMode = "static";
      app.stage.hitArea = app.screen;
      app.stage.on("pointertap", () => (selected = null));

      ready = true;
    })();

    return () => {
      destroyed = true;
      ready = false;
      for (const source of feeds.values()) source.close();
      feeds.clear();
      resizeObserver?.disconnect();
      // Only tear down once init has finished; otherwise the async block does it.
      if (app.renderer) app.destroy(true, { children: true });
      cars.clear();
      hardwareContainer = null;
    };
  });
</script>

<div
  class="screen"
  bind:this={container}
  style:aspect-ratio="{widthPixels} / {heightPixels}"
  role="img"
  aria-label="Live map of the lab floor with the cars on it"
></div>

<style>
  .screen {
    width: 100%;
    background: #fff;
    overflow: hidden;
  }

  .screen :global(canvas) {
    display: block;
    width: 100%;
    height: 100%;
  }
</style>
