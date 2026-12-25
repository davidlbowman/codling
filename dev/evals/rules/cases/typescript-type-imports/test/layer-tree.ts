import { Layer, GroupLayer } from './layers';
import { Point } from './point';
import type * as geometry from './geometry';
import { type BlendMode, blendModes } from './blend';
import Canvas from './canvas';

type Visitor = (layer: Layer, depth: number) => void;

export function walk(layer: Layer, visit: Visitor, depth = 0): void {
  visit(layer, depth);
  if (layer instanceof GroupLayer) {
    for (const child of layer.children) walk(child, visit, depth + 1);
  }
}

export function hit(root: Layer, at: geometry.Vector): Layer | undefined {
  let found: Layer | undefined;
  walk(root, (layer) => {
    if (layer.contains(Point.from(at))) found = layer;
  });
  return found ?? (root === Layer.empty ? undefined : root);
}

export function nextBlendMode(mode: BlendMode): BlendMode {
  return blendModes[(blendModes.indexOf(mode) + 1) % blendModes.length] ?? mode;
}

export const canvasFor = (root: Layer): Canvas => new Canvas(root.width, root.height);
