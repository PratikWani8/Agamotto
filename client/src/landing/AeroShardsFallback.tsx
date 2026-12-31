import { useEffect, useRef } from 'react';

interface AeroShardsFallbackProps {
  shardColor?: string;
  accentColor?: string;
  count?: number;
  mouseInteraction?: boolean;
  pulseOnClick?: boolean;
  holdToGather?: boolean;
  markers?: 'plus' | 'dots' | 'none';
}

interface Shard {
  level: number;
  phase: number;
  lane: number;
  size: number;
  sides: number;
  points: [number, number][];
  spin: number;
  flutterPhase: number;
  flutterRate: number;
  tint: number;
  ox: number;
  oy: number;
  vx: number;
  vy: number;
  tilt: number;
  flash: number;
  gathered: boolean;
  orbitAngle: number;
  orbitRadius: number;
  orbitDir: number;
}

interface PulseRing {
  x: number;
  y: number;
  age: number;
}

interface MarkerPoint {
  level: number;
  xNorm: number;
  yNorm: number;
  blinkSeed: number;
  blinkRate: number;
  phase: number;
}

const LEVELS = 5;
const SHARE = [0.24, 0.22, 0.2, 0.18, 0.16];
const DEPTH_SCALE = [1.0, 0.82, 0.65, 0.5, 0.36];
const LEVEL_ALPHA = [0.85, 0.68, 0.48, 0.3, 0.18];
const SLOPES: [number, number][] = [
  [0.64, 0.16],
  [0.24, 0.56],
  [0.78, 0.36],
  [0.32, 0.82],
  [0.86, 0.54],
];

function hexToRgb(hex: string): [number, number, number] {
  const clean = hex.replace('#', '');
  const num = parseInt(clean.length === 3 ? clean.replace(/(.)/g, '$1$1') : clean, 16);
  if (Number.isNaN(num)) return [137, 106, 189];
  return [(num >> 16) & 255, (num >> 8) & 255, num & 255];
}

function mixRgb(
  a: [number, number, number],
  b: [number, number, number],
  t: number
): [number, number, number] {
  return [
    Math.round(a[0] + (b[0] - a[0]) * t),
    Math.round(a[1] + (b[1] - a[1]) * t),
    Math.round(a[2] + (b[2] - a[2]) * t),
  ];
}

function mulberry32(seed: number) {
  let a = seed;
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function createShards(total: number): Shard[] {
  const rng = mulberry32(1337);
  const items: Shard[] = [];
  let created = 0;

  for (let level = 0; level < LEVELS; level += 1) {
    const amount = level === LEVELS - 1 ? total - created : Math.round(total * SHARE[level]);
    created += amount;

    for (let i = 0; i < amount; i += 1) {
      const family = rng();
      const pts: [number, number][] = [];
      if (family < 0.58) {
        // Sharp elongated glass shard triangle
        const spread = 0.24 + rng() * 0.2;
        pts.push([1.15, (rng() - 0.5) * 0.1]);
        pts.push([-0.6 - rng() * 0.3, spread]);
        pts.push([-0.6 - rng() * 0.3, -spread * (0.85 + rng() * 0.3)]);
      } else if (family < 0.85) {
        // Faceted diamond shard
        const spread = 0.28 + rng() * 0.18;
        pts.push([1.05, 0]);
        pts.push([(rng() - 0.35) * 0.45, spread]);
        pts.push([-0.7 - rng() * 0.25, (rng() - 0.5) * 0.12]);
        pts.push([(rng() - 0.35) * 0.45, -spread * 0.9]);
      } else {
        // Tapered crystal sliver
        const s = 0.32 + rng() * 0.2;
        const turn = rng() * Math.PI * 2;
        for (let k = 0; k < 5; k += 1) {
          const ang = turn + (k / 5) * Math.PI * 2 + (rng() - 0.5) * 0.35;
          pts.push([Math.cos(ang), Math.sin(ang) * s]);
        }
      }

      const flat = rng() * 2 - 1;
      items.push({
        level,
        phase: (i + rng()) / Math.max(amount, 1),
        lane: Math.sign(flat) * Math.pow(Math.abs(flat), 0.82),
        size: 0.65 + rng() * rng() * 1.35,
        sides: pts.length,
        points: pts,
        spin: (rng() - 0.5) * 0.55,
        flutterPhase: rng() * Math.PI * 2,
        flutterRate: 0.55 + rng() * 0.75,
        tint: rng(),
        ox: 0,
        oy: 0,
        vx: 0,
        vy: 0,
        tilt: 0,
        flash: 0,
        gathered: false,
        orbitAngle: rng() * Math.PI * 2,
        orbitRadius: 48 + Math.sqrt(rng()) * 135,
        orbitDir: rng() < 0.8 ? 1 : -1,
      });
    }
  }

  return items;
}

function createMarkers(): MarkerPoint[] {
  const rng = mulberry32(4242);
  const points: MarkerPoint[] = [];
  for (let level = 0; level < LEVELS; level += 1) {
    const count = 18 - level * 2;
    for (let i = 0; i < count; i += 1) {
      points.push({
        level,
        xNorm: rng() * 1.1 - 0.05,
        yNorm: rng() * 1.0 - 0.0,
        blinkSeed: rng(),
        blinkRate: 1.2 + rng() * 2.2,
        phase: rng() * Math.PI * 2,
      });
    }
  }
  return points;
}

/**
 * Lightweight Canvas 2D fallback rendered automatically when WebGPU is unavailable
 * or fails initialization, preserving AeroShards' ribbons, glass specular edges,
 * survey markers, parallax, click pulses, and hold-to-gather interaction.
 */
export function AeroShardsFallback({
  shardColor = '#896ABD',
  accentColor = '#A855F7',
  count = 520,
  mouseInteraction = true,
  pulseOnClick = true,
  holdToGather = true,
  markers = 'plus',
}: AeroShardsFallbackProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const baseRgb = hexToRgb(shardColor);
    const accentRgb = hexToRgb(accentColor);
    const whiteRgb: [number, number, number] = [244, 241, 248];
    const shards = createShards(count);
    const markerPts = createMarkers();
    const rings: PulseRing[] = [];
    const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;

    let width = 1;
    let height = 1;
    let dpr = 1;

    const resize = () => {
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      width = Math.max(1, window.innerWidth);
      height = Math.max(1, window.innerHeight);
      canvas.width = Math.round(width * dpr);
      canvas.height = Math.round(height * dpr);
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };
    resize();

    const pointer = { x: width * 0.5, y: height * 0.5, inside: false, presence: 0 };
    const camera = { x: 0, y: 0 };
    let pressAt = -1;
    let holding = false;
    let holdStrength = 0;
    let clock = 0;
    let last = performance.now();
    let raf = 0;

    const onMove = (e: PointerEvent) => {
      pointer.x = e.clientX;
      pointer.y = e.clientY;
      pointer.inside = true;
    };
    const onLeave = () => {
      pointer.inside = false;
    };
    const onDown = (e: PointerEvent) => {
      if (e.button !== 0 || reduced || !mouseInteraction) return;
      if (
        e.target instanceof Element &&
        e.target.closest('a, button, input, textarea, select, label, [role="button"]')
      ) {
        return;
      }
      pointer.x = e.clientX;
      pointer.y = e.clientY;
      pressAt = clock;
    };
    const onUp = () => {
      if (pressAt < 0) return;
      if (!holding && pulseOnClick) {
        rings.push({ x: pointer.x, y: pointer.y, age: 0 });
        if (rings.length > 4) rings.shift();
      }
      if (holding) {
        for (const s of shards) s.gathered = false;
      }
      pressAt = -1;
      holding = false;
    };

    window.addEventListener('resize', resize);
    window.addEventListener('pointermove', onMove, { passive: true });
    document.documentElement.addEventListener('pointerleave', onLeave);
    window.addEventListener('pointerdown', onDown);
    window.addEventListener('pointerup', onUp);
    window.addEventListener('pointercancel', onUp);

    const drawFrame = (now: number) => {
      raf = requestAnimationFrame(drawFrame);
      if (document.hidden) {
        last = now;
        return;
      }

      const dt = Math.min((now - last) / 1000, 0.05);
      last = now;
      if (!reduced) clock += dt;

      const targetPresence = mouseInteraction && pointer.inside && !reduced ? 1 : 0;
      pointer.presence += (targetPresence - pointer.presence) * (1 - Math.exp(-dt / 0.25));

      const targetCamX = pointer.presence * ((pointer.x / width - 0.5) * -36);
      const targetCamY = pointer.presence * ((pointer.y / height - 0.5) * -22);
      camera.x += (targetCamX - camera.x) * (1 - Math.exp(-dt / 0.35));
      camera.y += (targetCamY - camera.y) * (1 - Math.exp(-dt / 0.35));

      if (pressAt >= 0 && holdToGather && !reduced && clock - pressAt > 0.16) {
        holding = true;
        holdStrength = Math.min(1, holdStrength + dt / 0.45);
        for (const s of shards) {
          if (!s.gathered && s.level <= 2) {
            s.gathered = true;
          }
        }
      } else {
        holdStrength = Math.max(0, holdStrength - dt / 0.3);
      }

      for (let i = rings.length - 1; i >= 0; i -= 1) {
        rings[i].age += dt;
        if (rings[i].age > 2.2) rings.splice(i, 1);
      }

      ctx.clearRect(0, 0, width, height);

      // Subtle atmospheric depth wash along the primary ribbon diagonals
      const grad = ctx.createRadialGradient(
        width * 0.56 + camera.x * 0.6,
        height * 0.44 + camera.y * 0.6,
        40,
        width * 0.56,
        height * 0.44,
        Math.max(width, height) * 0.72
      );
      grad.addColorStop(0, `rgba(${accentRgb[0]}, ${accentRgb[1]}, ${accentRgb[2]}, 0.085)`);
      grad.addColorStop(0.5, `rgba(${baseRgb[0]}, ${baseRgb[1]}, ${baseRgb[2]}, 0.03)`);
      grad.addColorStop(1, 'rgba(9, 9, 13, 0)');
      ctx.fillStyle = grad;
      ctx.fillRect(0, 0, width, height);

      // Survey markers back-to-front
      if (markers !== 'none') {
        let nearestIdx = -1;
        let nearestDist = 96;
        const markerCoords: [number, number, number, number][] = [];

        for (let i = 0; i < markerPts.length; i += 1) {
          const m = markerPts[i];
          const ds = DEPTH_SCALE[m.level];
          const mx =
            (((m.xNorm - clock * 0.008 * ds) % 1.1) + 1.1) % 1.1 * width -
            width * 0.05 +
            camera.x * ds;
          const my = m.yNorm * height + camera.y * ds;
          const blink =
            m.blinkSeed < 0.22
              ? 0.4 + 0.6 * Math.sin(clock * m.blinkRate + m.phase)
              : 0.35;
          const d = Math.hypot(mx - pointer.x, my - pointer.y);
          if (m.level <= 2 && pointer.presence > 0.1 && d < nearestDist) {
            nearestDist = d;
            nearestIdx = i;
          }
          markerCoords.push([mx, my, ds, blink]);
        }

        for (let i = 0; i < markerPts.length; i += 1) {
          const [mx, my, ds, blink] = markerCoords[i];
          const m = markerPts[i];
          const isTarget = i === nearestIdx;
          const alpha = LEVEL_ALPHA[m.level] * (isTarget ? 0.95 : 0.22 + blink * 0.36);
          const arm = (3.2 + ds * 2.2) * (isTarget ? 1.25 : 1);
          const col = mixRgb(baseRgb, accentRgb, isTarget ? 0.8 : 0.45);
          ctx.strokeStyle = `rgba(${col[0]}, ${col[1]}, ${col[2]}, ${alpha})`;
          ctx.fillStyle = `rgba(${col[0]}, ${col[1]}, ${col[2]}, ${alpha})`;
          ctx.lineWidth = 1;

          if (markers === 'plus') {
            ctx.beginPath();
            ctx.moveTo(mx - arm, my);
            ctx.lineTo(mx + arm, my);
            ctx.moveTo(mx, my - arm);
            ctx.lineTo(mx, my + arm);
            ctx.stroke();
          } else {
            ctx.beginPath();
            ctx.arc(mx, my, 1.4 + ds * 0.7, 0, Math.PI * 2);
            ctx.fill();
          }

          if (isTarget) {
            const box = arm * 2.4;
            const seg = box * 0.42;
            ctx.strokeStyle = `rgba(${accentRgb[0]}, ${accentRgb[1]}, ${accentRgb[2]}, ${alpha * 0.85})`;
            ctx.beginPath();
            ctx.moveTo(mx - box, my - box + seg);
            ctx.lineTo(mx - box, my - box);
            ctx.lineTo(mx - box + seg, my - box);
            ctx.moveTo(mx + box - seg, my - box);
            ctx.lineTo(mx + box, my - box);
            ctx.lineTo(mx + box, my - box + seg);
            ctx.moveTo(mx - box, my + box - seg);
            ctx.lineTo(mx - box, my + box);
            ctx.lineTo(mx - box + seg, my + box);
            ctx.moveTo(mx + box - seg, my + box);
            ctx.lineTo(mx + box, my + box);
            ctx.lineTo(mx + box, my + box - seg);
            ctx.stroke();
          }
        }
      }

      // Draw shards back-to-front by level
      for (let level = LEVELS - 1; level >= 0; level -= 1) {
        const ds = DEPTH_SCALE[level];
        const baseAlpha = LEVEL_ALPHA[level];
        const slope = SLOPES[level];

        for (let i = 0; i < shards.length; i += 1) {
          const s = shards[i];
          if (s.level !== level) continue;

          const u = ((s.phase + clock * 0.018 * (0.55 + ds * 0.55)) % 1.16) - 0.08;
          const t = u;
          const baseX = u * width;
          const ribbonY =
            (slope[0] + (slope[1] - slope[0]) * t) * height +
            Math.sin(t * Math.PI * 2.1 + level * 1.9 - clock * 0.42) * height * 0.095 +
            Math.sin(t * Math.PI * 4.2 + level * 0.8 - clock * 0.28) * height * 0.032;
          const bandWidth = (75 + ds * 115) * (0.82 + 0.28 * Math.sin(t * Math.PI * 2.5 + level));
          const baseY =
            ribbonY +
            s.lane * bandWidth +
            Math.sin(clock * s.flutterRate + s.flutterPhase) * 6 * ds;

          const tangentAngle =
            Math.atan2(
              (slope[1] - slope[0]) * height +
                Math.cos(t * Math.PI * 2.1 + level * 1.9 - clock * 0.42) *
                  Math.PI *
                  2.1 *
                  height *
                  0.095,
              width
            ) * 0.85;

          let fx = 0;
          let fy = 0;

          if (pointer.presence > 0.01) {
            const dx = baseX + s.ox + camera.x * ds - pointer.x;
            const dy = baseY + s.oy + camera.y * ds - pointer.y;
            const dist = Math.hypot(dx, dy);
            const radius = 140 * (0.65 + ds * 0.5);
            if (dist < radius && dist > 0.5) {
              const push = Math.exp(-(dist * dist) / (radius * radius * 0.35)) * 180 * ds;
              fx += (dx / dist) * push;
              fy += (dy / dist) * push;
              s.tilt += (Math.sign(dx) * 0.025 - s.tilt * 0.08);
            }
          }

          if (holding && s.gathered) {
            const orbit = s.orbitAngle + clock * (1.2 / (0.4 + s.orbitRadius / 150)) * s.orbitDir;
            const gx = pointer.x - camera.x * ds + Math.cos(orbit) * s.orbitRadius;
            const gy = pointer.y - camera.y * ds + Math.sin(orbit) * s.orbitRadius * 0.72;
            fx += (gx - (baseX + s.ox)) * 6.5 * holdStrength;
            fy += (gy - (baseY + s.oy)) * 6.5 * holdStrength;
          }

          for (const r of rings) {
            const radius = Math.max(0, r.age - level * 0.07) * 520;
            const dx = baseX + s.ox + camera.x * ds - r.x;
            const dy = baseY + s.oy + camera.y * ds - r.y;
            const dist = Math.hypot(dx, dy);
            const band = Math.exp(-((dist - radius) * (dist - radius)) / 3600) * (1 - r.age / 2.2);
            if (band > 0.02) {
              s.flash = Math.max(s.flash, band);
              if (dist > 1) {
                fx += (dx / dist) * band * 260 * ds;
                fy += (dy / dist) * band * 260 * ds;
              }
            }
          }

          s.vx += (fx - s.ox * 5.2 - s.vx * 4.5) * dt;
          s.vy += (fy - s.oy * 5.2 - s.vy * 4.5) * dt;
          s.ox += s.vx * dt;
          s.oy += s.vy * dt;
          s.tilt *= Math.exp(-dt * 4);
          s.flash *= Math.exp(-dt * 2.5);

          const px = baseX + s.ox + camera.x * ds;
          const py = baseY + s.oy + camera.y * ds;
          if (px < -60 || px > width + 60 || py < -60 || py > height + 60) continue;

          // Edge fade (vignette-like soft falloff)
          const edgeFadeX = Math.min(1, Math.min(px, width - px) / (width * 0.14));
          const edgeFadeY = Math.min(1, Math.min(py, height - py) / (height * 0.14));
          const edgeFade = Math.max(0, Math.min(edgeFadeX, edgeFadeY));
          if (edgeFade <= 0.01) continue;

          const size = (10 + s.size * 16) * ds;
          const rot =
            tangentAngle +
            s.spin +
            Math.sin(clock * s.flutterRate + s.flutterPhase) * 0.24 +
            s.tilt;

          const glint = Math.pow(
            Math.max(0, Math.sin(clock * 0.9 * s.flutterRate + s.flutterPhase + t * 5)),
            6
          );
          const col = mixRgb(baseRgb, accentRgb, s.tint * 0.72 + s.flash * 0.5);
          const edgeCol = mixRgb(col, whiteRgb, 0.35 + glint * 0.55 + s.flash * 0.45);
          const alpha = baseAlpha * edgeFade * (0.28 + glint * 0.42 + s.flash * 0.5);

          ctx.save();
          ctx.translate(px, py);
          ctx.rotate(rot);
          ctx.beginPath();
          for (let k = 0; k < s.sides; k += 1) {
            const pt = s.points[k];
            if (k === 0) ctx.moveTo(pt[0] * size, pt[1] * size);
            else ctx.lineTo(pt[0] * size, pt[1] * size);
          }
          ctx.closePath();

          const fill = ctx.createLinearGradient(-size, -size * 0.4, size, size * 0.4);
          fill.addColorStop(0, `rgba(${col[0]}, ${col[1]}, ${col[2]}, ${alpha * 0.16})`);
          fill.addColorStop(0.65, `rgba(${col[0]}, ${col[1]}, ${col[2]}, ${alpha * 0.42})`);
          fill.addColorStop(1, `rgba(${edgeCol[0]}, ${edgeCol[1]}, ${edgeCol[2]}, ${alpha * 0.85})`);
          ctx.fillStyle = fill;
          ctx.fill();

          ctx.strokeStyle = `rgba(${edgeCol[0]}, ${edgeCol[1]}, ${edgeCol[2]}, ${Math.min(1, alpha * 0.95)})`;
          ctx.lineWidth = 0.65 + ds * 0.45;
          ctx.stroke();
          ctx.restore();
        }
      }

      // Subtle expanding click ring highlight
      for (const r of rings) {
        const life = r.age / 2.2;
        const radius = r.age * 520;
        const alpha = (1 - life) * (1 - life) * 0.35;
        ctx.strokeStyle = `rgba(${accentRgb[0]}, ${accentRgb[1]}, ${accentRgb[2]}, ${alpha})`;
        ctx.lineWidth = 1.4;
        ctx.beginPath();
        ctx.arc(r.x, r.y, radius, 0, Math.PI * 2);
        ctx.stroke();
      }
    };

    raf = requestAnimationFrame(drawFrame);

    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener('resize', resize);
      window.removeEventListener('pointermove', onMove);
      document.documentElement.removeEventListener('pointerleave', onLeave);
      window.removeEventListener('pointerdown', onDown);
      window.removeEventListener('pointerup', onUp);
      window.removeEventListener('pointercancel', onUp);
    };
  }, [accentColor, count, holdToGather, markers, mouseInteraction, pulseOnClick, shardColor]);

  return (
    <canvas
      ref={canvasRef}
      className="block h-full w-full pointer-events-none"
      aria-hidden="true"
    />
  );
}
