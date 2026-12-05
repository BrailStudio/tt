import { useEffect, useMemo, useRef, useState, type CSSProperties, type PointerEvent as RPointerEvent } from "react";
import defaultSkin from "../assets/default-skin.png";

type Face = "right" | "front" | "left" | "back" | "top" | "bottom";
type Rect = [number, number, number, number];

/** Texture rectangles of a Minecraft box whose unfolded layout starts at (u, v). */
function boxUV(u: number, v: number, w: number, h: number, d: number): Record<Face, Rect> {
  return {
    right: [u, v + d, d, h],
    front: [u + d, v + d, w, h],
    left: [u + d + w, v + d, d, h],
    back: [u + 2 * d + w, v + d, w, h],
    top: [u + d, v, w, d],
    bottom: [u + d + w, v, w, d],
  };
}

interface Part { w: number; h: number; d: number; x: number; y: number; base: [number, number]; over: [number, number] }

function parts(slim: boolean): Part[] {
  const aw = slim ? 3 : 4;
  // y is measured from the middle of the 32-texel-tall model
  return [
    { w: 8, h: 8, d: 8, x: 0, y: -12, base: [0, 0], over: [32, 0] },
    { w: 8, h: 12, d: 4, x: 0, y: -2, base: [16, 16], over: [16, 32] },
    { w: aw, h: 12, d: 4, x: -(4 + aw / 2), y: -2, base: [40, 16], over: [40, 32] },
    { w: aw, h: 12, d: 4, x: 4 + aw / 2, y: -2, base: [32, 48], over: [48, 48] },
    { w: 4, h: 12, d: 4, x: -2, y: 10, base: [0, 16], over: [0, 32] },
    { w: 4, h: 12, d: 4, x: 2, y: 10, base: [16, 48], over: [0, 48] },
  ];
}

/** Draws the skin onto a 64x64 canvas. Old 64x32 skins get their missing left limbs mirrored in. */
function normalise(img: HTMLImageElement): HTMLCanvasElement {
  const c = document.createElement("canvas");
  c.width = 64;
  c.height = 64;
  const ctx = c.getContext("2d")!;
  ctx.imageSmoothingEnabled = false;
  ctx.drawImage(img, 0, 0);
  if (img.height === 32) {
    const flip = (sx: number, sy: number, w: number, h: number, dx: number, dy: number) => {
      ctx.save();
      ctx.translate(dx + w, dy);
      ctx.scale(-1, 1);
      ctx.drawImage(img, sx, sy, w, h, 0, 0, w, h);
      ctx.restore();
    };
    const limb = (sx: number, sy: number, dx: number, dy: number) => {
      flip(sx + 4, sy, 4, 4, dx + 4, dy);
      flip(sx + 8, sy, 4, 4, dx + 8, dy);
      flip(sx, sy + 4, 4, 12, dx + 8, dy + 4);
      flip(sx + 4, sy + 4, 4, 12, dx + 4, dy + 4);
      flip(sx + 8, sy + 4, 4, 12, dx, dy + 4);
      flip(sx + 12, sy + 4, 4, 12, dx + 12, dy + 4);
    };
    limb(0, 16, 16, 48);
    limb(40, 16, 32, 48);
  }
  return c;
}

function crop(src: HTMLCanvasElement, [x, y, w, h]: Rect): string {
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  const ctx = c.getContext("2d")!;
  ctx.imageSmoothingEnabled = false;
  ctx.drawImage(src, x, y, w, h, 0, 0, w, h);
  return c.toDataURL();
}

const FACES: Face[] = ["right", "front", "left", "back", "top", "bottom"];

function faceStyle(face: Face, W: number, H: number, D: number, S: number, url: string): CSSProperties {
  const dims: Record<Face, [number, number]> = {
    front: [W, H], back: [W, H], right: [D, H], left: [D, H], top: [W, D], bottom: [W, D],
  };
  const move: Record<Face, string> = {
    front: `translateZ(${(D * S) / 2}px)`,
    back: `rotateY(180deg) translateZ(${(D * S) / 2}px)`,
    right: `rotateY(-90deg) translateZ(${(W * S) / 2}px)`,
    left: `rotateY(90deg) translateZ(${(W * S) / 2}px)`,
    top: `rotateX(90deg) translateZ(${(H * S) / 2}px)`,
    bottom: `rotateX(-90deg) translateZ(${(H * S) / 2}px)`,
  };
  const [fw, fh] = dims[face];
  return {
    width: fw * S,
    height: fh * S,
    marginLeft: -(fw * S) / 2,
    marginTop: -(fh * S) / 2,
    transform: move[face],
    backgroundImage: `url(${url})`,
  };
}

interface Props { src?: string | null; slim?: boolean; scale?: number; spin?: boolean }

export default function SkinPreview({ src, slim = false, scale = 9, spin = true }: Props) {
  const [canvas, setCanvas] = useState<HTMLCanvasElement | null>(null);
  const rig = useRef<HTMLDivElement>(null);
  const angle = useRef(-28);
  const drag = useRef<{ x: number; a: number } | null>(null);

  useEffect(() => {
    let live = true;
    const img = new Image();
    img.onload = () => live && setCanvas(normalise(img));
    img.onerror = () => {
      if (!live || src === defaultSkin) return;
      const fallback = new Image();
      fallback.onload = () => live && setCanvas(normalise(fallback));
      fallback.src = defaultSkin;
    };
    img.src = src || defaultSkin;
    return () => { live = false; };
  }, [src]);

  const textures = useMemo(() => {
    if (!canvas) return null;
    return parts(slim).map((p) => ({
      p,
      base: Object.fromEntries(FACES.map((f) => [f, crop(canvas, boxUV(p.base[0], p.base[1], p.w, p.h, p.d)[f])])) as Record<Face, string>,
      over: Object.fromEntries(FACES.map((f) => [f, crop(canvas, boxUV(p.over[0], p.over[1], p.w, p.h, p.d)[f])])) as Record<Face, string>,
    }));
  }, [canvas, slim]);

  useEffect(() => {
    const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    let raf = 0;
    const tick = () => {
      if (spin && !reduce && !drag.current) angle.current += 0.45;
      if (rig.current) rig.current.style.transform = `rotateX(-9deg) rotateY(${angle.current}deg)`;
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [spin]);

  const down = (e: RPointerEvent) => {
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    drag.current = { x: e.clientX, a: angle.current };
  };
  const move = (e: RPointerEvent) => {
    if (drag.current) angle.current = drag.current.a + (e.clientX - drag.current.x) * 0.8;
  };
  const up = () => { drag.current = null; };

  const height = 32 * scale;
  return (
    <div
      className="skin3d"
      style={{ height: height + 60, width: height * 0.9 }}
      onPointerDown={down}
      onPointerMove={move}
      onPointerUp={up}
      onPointerCancel={up}
      role="img"
      aria-label="3D preview of the skin. Drag to turn it."
    >
      <div className="skin3d-rig" ref={rig} style={{ height, width: 16 * scale }}>
        {textures?.map(({ p, base, over }, i) => (
          <div key={i} className="skin3d-part" style={{ transform: `translate3d(${p.x * scale}px, ${p.y * scale}px, 0)` }}>
            {FACES.map((f) => <div key={f} className="skin3d-face" style={faceStyle(f, p.w, p.h, p.d, scale, base[f])} />)}
            {FACES.map((f) => (
              <div key={"o" + f} className="skin3d-face" style={faceStyle(f, p.w + 1, p.h + 1, p.d + 1, scale, over[f])} />
            ))}
          </div>
        ))}
      </div>
    </div>
  );
}
