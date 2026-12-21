/** A spot on the lab floor, in cm from the room origin (as on the map). */
export type FloorPoint = { x: number; y: number };

/** A spot in a view of the floor (map or video), 0..1 from its top left. */
export type ViewPoint = { u: number; v: number };

// The camera sees the floor at an angle, so its picture maps to the floor
// through a homography. It was fitted to the six corners of the track outline,
// which the stream draws in red and boundaries001.ts gives in cm; they agree
// to about 0.1 cm. Fit it again if the camera moves.
//
// Corners in the picture (0..1 from its top left) -> floor in cm:
//   0.55373, 0.17064 -> 424.9, 254.5    0.19281, 0.19332 -> 293.0, 254.5
//   0.15000, 0.60840 -> 293.0, 133.3    0.91037, 0.55841 -> 524.3, 133.3
//   0.84187, 0.24030 -> 524.3, 224.4    0.56043, 0.25837 -> 424.9, 224.4
const CAMERA_TO_FLOOR = [
  [415.545482, 205.420861, 205.996406],
  [-18.42652, -252.480205, 335.374567],
  [0.0246232, 0.5565963, 1],
];

// The way back is the inverse matrix. Its scale cancels out in the division, so
// the cross products of the rows (its columns) are enough.
const cross = (a: number[], b: number[]) => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
];
const [ROW_X, ROW_Y, ROW_W] = CAMERA_TO_FLOOR;
const FLOOR_TO_CAMERA = [cross(ROW_Y, ROW_W), cross(ROW_W, ROW_X), cross(ROW_X, ROW_Y)];

// The desk hides the floor below the track's lower edge.
const DESK_EDGE_Y_CM = 133.3;

/**
 * The floor under a point of the camera picture (0..1 from its top left), or
 * null where the picture shows the desk instead.
 */
export function cameraToFloor({ u, v }: ViewPoint): FloorPoint | null {
  const [x, y, w] = CAMERA_TO_FLOOR.map((row) => row[0] * u + row[1] * v + row[2]);
  const point = { x: x / w, y: y / w };
  return point.y < DESK_EDGE_Y_CM ? null : point;
}

const isInView = ({ u, v }: ViewPoint) => u >= 0 && u <= 1 && v >= 0 && v <= 1;

/** Where a floor point is in the camera picture, or null if it isn't seen. */
export function floorToCamera({ x, y }: FloorPoint): ViewPoint | null {
  if (y < DESK_EDGE_Y_CM) return null;
  const [a, b, c] = FLOOR_TO_CAMERA;
  const [u, v, w] = [0, 1, 2].map((i) => a[i] * x + b[i] * y + c[i]);
  const at = { u: u / w, v: v / w };
  return isInView(at) ? at : null;
}

/** Which part of the room the map shows, and its drawing size in CSS pixels. */
export const MAP_VIEW = {
  widthPixels: 800,
  heightPixels: 533,
  pixelsPerMeter: 266,
  bottomLeftXCm: 270,
  bottomLeftYCm: 100,
};
const MAP_WIDTH_CM = (MAP_VIEW.widthPixels / MAP_VIEW.pixelsPerMeter) * 100;
const MAP_HEIGHT_CM = (MAP_VIEW.heightPixels / MAP_VIEW.pixelsPerMeter) * 100;

export function mapToFloor({ u, v }: ViewPoint): FloorPoint {
  return {
    x: MAP_VIEW.bottomLeftXCm + u * MAP_WIDTH_CM,
    y: MAP_VIEW.bottomLeftYCm + (1 - v) * MAP_HEIGHT_CM,
  };
}

/** Where a floor point is on the map, or null if it's off the map. */
export function floorToMap({ x, y }: FloorPoint): ViewPoint | null {
  const at = {
    u: (x - MAP_VIEW.bottomLeftXCm) / MAP_WIDTH_CM,
    v: 1 - (y - MAP_VIEW.bottomLeftYCm) / MAP_HEIGHT_CM,
  };
  return isInView(at) ? at : null;
}

/** Where the pointer is inside an element, 0..1 from its top left. */
export function pointerWithin(event: MouseEvent & { currentTarget: Element }): ViewPoint {
  const box = event.currentTarget.getBoundingClientRect();
  return {
    u: (event.clientX - box.left) / box.width,
    v: (event.clientY - box.top) / box.height,
  };
}

// How far from a car's centre still counts as pointing at it. Generous, as on
// the map: the camera sees the car's top a bit behind where it stands.
const CAR_REACH_CM = 20;

/** The plate of the car nearest to a floor point, or null if none is there. */
export function carAt(point: FloorPoint, poses: Record<string, FloorPoint>): string | null {
  let nearest: string | null = null;
  let reach = CAR_REACH_CM;
  for (const [plate, pose] of Object.entries(poses)) {
    const distance = Math.hypot(pose.x - point.x, pose.y - point.y);
    if (distance <= reach) {
      nearest = plate;
      reach = distance;
    }
  }
  return nearest;
}

export function formatFloorPoint(point: FloorPoint) {
  return `${Math.round(point.x)}, ${Math.round(point.y)} cm`;
}
