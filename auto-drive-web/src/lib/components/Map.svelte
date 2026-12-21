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
  import type * as PIXI from "pixi.js";
  import { endpointRoot } from "../../endpoint";
  import FloorCursor from "./Game/Vehicles/FloorCursor.svelte";
  import {
    MAP_VIEW,
    floorToMap,
    mapToFloor,
    pointerWithin,
    type FloorPoint,
  } from "./Game/Vehicles/floor";

  // Pixi is loaded lazily so navigating to the page doesn't wait for it.
  // The download starts as soon as this component's module is evaluated,
  // i.e. in parallel with the page rendering, not after mount.
  type Scene = typeof import("./Vehicles/Map/scene");
  let scenePromise: Promise<Scene> | null = null;
  function loadScene() {
    scenePromise ??= import("./Vehicles/Map/scene").catch((err) => {
      scenePromise = null; // let a later mount retry
      throw err;
    });
    return scenePromise;
  }
  loadScene();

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
    cursor = $bindable<FloorPoint | null>(null),
  }: {
    plates?: string[];
    signal?: MapSignal;
    carsOnMap?: number;
    poses?: Record<string, CarPose>;
    selected?: string | null;
    /** The floor under the pointer, shared with the video; null when none. */
    cursor?: FloorPoint | null;
  } = $props();

  type CarSprite = { body: PIXI.Container; ring: PIXI.Graphics };
  // Plain (not $state): Pixi objects and EventSources must not be proxied.
  const cars = new Map<string, CarSprite>();
  const feeds = new Map<string, EventSource>();
  let hardwareContainer: PIXI.Container | null = null;
  let scene: Scene | null = null;

  // Set once Pixi is ready, so the feeds only open when cars can be drawn.
  let ready = $state(false);
  // How each vehicle's stream is doing; together they make `signal`.
  let feedSignals = $state<Record<string, MapSignal>>({});

  // Red square around the selected car, in cm (the car is about 21 x 14 cm).
  function createRing() {
    const ring = new scene!.PIXI.Graphics();
    ring.rect(-17, -17, 34, 34);
    ring.stroke({ color: 0xff3c3c, width: 2.5, alpha: 0.5 });
    ring.visible = false;
    return ring;
  }

  $effect(() => {
    // Read outside the loop: `cars` isn't reactive and starts empty, so the
    // effect would otherwise never depend on `selected`.
    const current = selected;
    for (const [plate, car] of cars) car.ring.visible = plate === current;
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
    const { PIXI, createHardware001 } = scene!;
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

  // The canvas is drawn at this size and scales to fit its box.
  const { widthPixels, heightPixels, pixelsPerMeter, bottomLeftXCm, bottomLeftYCm } =
    MAP_VIEW;

  function onpointermove(event: PointerEvent & { currentTarget: Element }) {
    hovered = true;
    cursor = mapToFloor(pointerWithin(event));
  }

  function onpointerleave() {
    hovered = false;
    cursor = null;
  }

  let hovered = $state(false);
  const cursorAt = $derived(cursor && floorToMap(cursor));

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
    let app: PIXI.Application | null = null;

    (async () => {
      const loaded = await loadScene();
      if (destroyed) return;
      const built = await loaded.createScene({
        widthPixels,
        heightPixels,
        pixelsPerMeter,
        bottomLeftXCm,
        bottomLeftYCm,
        resolution: resolutionFor(container.clientWidth),
      });

      // Left the page while Pixi was starting up.
      if (destroyed) {
        built.app.destroy(true, { children: true });
        return;
      }

      scene = loaded;
      app = built.app;
      hardwareContainer = built.hardwareContainer;
      container.appendChild(app.canvas);

      resizeObserver = new ResizeObserver(([entry]) => {
        const resolution = resolutionFor(entry.contentRect.width);
        if (app && resolution !== app.renderer.resolution) {
          app.renderer.resize(widthPixels, heightPixels, resolution);
        }
      });
      resizeObserver.observe(container);

      // Clicking the floor (anything but a car) clears the selection.
      app.stage.eventMode = "static";
      app.stage.hitArea = app.screen;
      app.stage.on("pointertap", () => (selected = null));

      ready = true;
    })().catch((err) => console.error("Failed to start the map", err));

    return () => {
      destroyed = true;
      ready = false;
      for (const source of feeds.values()) source.close();
      feeds.clear();
      resizeObserver?.disconnect();
      app?.destroy(true, { children: true });
      app = null;
      cars.clear();
      hardwareContainer = null;
    };
  });
</script>

<div
  class="screen"
  class:ready
  bind:this={container}
  {onpointermove}
  {onpointerleave}
  style:aspect-ratio="{widthPixels} / {heightPixels}"
  role="img"
  aria-label="Live map of the lab floor with the cars on it"
>
  {#if cursor && cursorAt}
    <FloorCursor at={cursorAt} point={cursor} mark={!hovered} />
  {/if}
</div>

<style>
  /* Until Pixi is up, the box holds its size with a floor-like tint, so
     the page lays out at once and the map fades in over it. */
  .screen {
    position: relative;
    width: 100%;
    background: #e4e4f2;
    cursor: crosshair;
    overflow: hidden;
  }

  .screen :global(canvas) {
    display: block;
    width: 100%;
    height: 100%;
    opacity: 0;
    transition: opacity 180ms ease-out;
  }

  .screen.ready :global(canvas) {
    opacity: 1;
  }

  @media (prefers-reduced-motion: reduce) {
    .screen :global(canvas) {
      transition: none;
    }
  }
</style>
