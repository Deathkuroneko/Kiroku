export interface ComfyMeta {
  steps: string;
  cfg: string;
  sampler: string;
  scheduler: string;
  seed: string;
  clipSkip: string;
  extraText: string;
  hasComfyMeta: boolean;
}

export interface ComfyMetaInput {
  steps?: string;
  cfg?: string;
  sampler?: string;
  scheduler?: string;
  seed?: string;
  clipSkip?: string;
  extraText?: string;
}

export interface TextUrlSegment {
  type: "text" | "url";
  value: string;
}

// Compact whitespace-delimited tokens (e.g. `p:29 cfg:5,5 m:euler_a p:normal`)
const STEPS_TOKEN_RE = /^(?:steps|p):(\d+(?:[.,]\d+)?)$/i;
const CFG_TOKEN_RE = /^(?:cfg|cfgscale):(\d+(?:[.,]\d+)?)$/i;
const SAMPLER_TOKEN_RE = /^(?:m|sampler):([a-z0-9_+-]+)$/i;
const SCHEDULER_EXPLICIT_RE = /^(?:s|sched|scheduler):([a-z0-9_+-]+)$/i;
const SCHEDULER_P_ALIAS_RE = /^p:([a-z][a-z0-9_+-]*)$/i;
const SEED_TOKEN_RE = /^seed:(-?\d+)$/i;
const CLIP_SKIP_TOKEN_RE = /^(?:clipskip|clip_skip):(\d+)$/i;

// Civitai / A1111 key-value pairs (may contain spaces in key or value, e.g. `sampler: Euler a`)
const KV_STEPS_RE = /^steps\s*:\s*(\d+(?:[.,]\d+)?)$/i;
const KV_CFG_RE = /^(?:cfgScale|cfg\s*scale|cfg)\s*:\s*(\d+(?:[.,]\d+)?)$/i;
const KV_SAMPLER_RE = /^sampler\s*:\s*([a-z0-9_+\-. ]+)$/i;
const KV_SCHEDULER_RE = /^(?:scheduler|sched|schedule\s*type)\s*:\s*([a-z0-9_+\-. ]+)$/i;
const KV_SEED_RE = /^seed\s*:\s*(-?\d+)$/i;
const KV_CLIP_SKIP_RE = /^(?:clipSkip|clip[\s_]*skip)\s*:\s*(\d+)$/i;

const URL_RE = /https?:\/\/[^\s]+/gi;

function normalizeDecimal(value: string): string {
  return value.trim().replace(",", ".");
}

function tryMatchCivitaiChunk(chunk: string, state: ComfyMeta): boolean {
  const c = chunk.trim();
  if (!c || /^https?:\/\//i.test(c)) return false;

  const stepsM = !state.steps ? c.match(KV_STEPS_RE) : null;
  if (stepsM) {
    state.steps = normalizeDecimal(stepsM[1]);
    return true;
  }

  const cfgM = !state.cfg ? c.match(KV_CFG_RE) : null;
  if (cfgM) {
    state.cfg = normalizeDecimal(cfgM[1]);
    return true;
  }

  const samplerM = !state.sampler ? c.match(KV_SAMPLER_RE) : null;
  if (samplerM) {
    state.sampler = samplerM[1].trim();
    return true;
  }

  const schedM = !state.scheduler ? c.match(KV_SCHEDULER_RE) : null;
  if (schedM) {
    state.scheduler = schedM[1].trim();
    return true;
  }

  const seedM = !state.seed ? c.match(KV_SEED_RE) : null;
  if (seedM) {
    state.seed = seedM[1].trim();
    return true;
  }

  const clipM = !state.clipSkip ? c.match(KV_CLIP_SKIP_RE) : null;
  if (clipM) {
    state.clipSkip = clipM[1].trim();
    return true;
  }

  return false;
}

function tryMatchCompactToken(token: string, state: ComfyMeta): boolean {
  const stepsM = !state.steps ? token.match(STEPS_TOKEN_RE) : null;
  if (stepsM) {
    state.steps = normalizeDecimal(stepsM[1]);
    return true;
  }

  const cfgM = !state.cfg ? token.match(CFG_TOKEN_RE) : null;
  if (cfgM) {
    state.cfg = normalizeDecimal(cfgM[1]);
    return true;
  }

  const samplerM = !state.sampler ? token.match(SAMPLER_TOKEN_RE) : null;
  if (samplerM) {
    state.sampler = samplerM[1];
    return true;
  }

  const schedExplicit = !state.scheduler ? token.match(SCHEDULER_EXPLICIT_RE) : null;
  if (schedExplicit) {
    state.scheduler = schedExplicit[1];
    return true;
  }

  const schedAlias = !state.scheduler ? token.match(SCHEDULER_P_ALIAS_RE) : null;
  if (schedAlias) {
    state.scheduler = schedAlias[1];
    return true;
  }

  const seedM = !state.seed ? token.match(SEED_TOKEN_RE) : null;
  if (seedM) {
    state.seed = seedM[1];
    return true;
  }

  const clipM = !state.clipSkip ? token.match(CLIP_SKIP_TOKEN_RE) : null;
  if (clipM) {
    state.clipSkip = clipM[1];
    return true;
  }

  return false;
}

export function parseComfyDescription(description?: string | null): ComfyMeta {
  const state: ComfyMeta = {
    steps: "",
    cfg: "",
    sampler: "",
    scheduler: "",
    seed: "",
    clipSkip: "",
    extraText: "",
    hasComfyMeta: false,
  };

  if (!description || !description.trim()) return state;

  const extraLines: string[] = [];

  for (const rawLine of description.split(/\r?\n/)) {
    const trimmed = rawLine.trim();
    if (!trimmed) continue;

    // Split on `, ` (comma + whitespace) so decimal commas like `cfg:5,5` stay intact.
    const commaChunks = trimmed.split(/,\s+/);
    const remainingChunks: string[] = [];

    for (const chunk of commaChunks) {
      if (tryMatchCivitaiChunk(chunk, state)) {
        continue;
      }

      const remainingTokens: string[] = [];
      for (const token of chunk.trim().split(/\s+/)) {
        if (!token) continue;
        if (!tryMatchCompactToken(token, state)) {
          remainingTokens.push(token);
        }
      }

      if (remainingTokens.length > 0) {
        remainingChunks.push(remainingTokens.join(" "));
      }
    }

    if (remainingChunks.length > 0) {
      extraLines.push(remainingChunks.join(", "));
    }
  }

  state.extraText = extraLines.join("\n");
  state.hasComfyMeta = Boolean(
    state.steps ||
      state.cfg ||
      state.sampler ||
      state.scheduler ||
      state.seed ||
      state.clipSkip,
  );
  return state;
}

export function buildComfyDescription(input: ComfyMetaInput): string {
  const parts: string[] = [];
  const steps = (input.steps ?? "").trim();
  const cfg = (input.cfg ?? "").trim();
  const sampler = (input.sampler ?? "").trim();
  const scheduler = (input.scheduler ?? "").trim();
  const seed = (input.seed ?? "").trim();
  const clipSkip = (input.clipSkip ?? "").trim();
  const extra = (input.extraText ?? "").trim();

  if (steps) parts.push(`p:${normalizeDecimal(steps)}`);
  if (cfg) parts.push(`cfg:${normalizeDecimal(cfg)}`);
  if (sampler) parts.push(sampler.includes(" ") ? `sampler: ${sampler}` : `m:${sampler}`);
  if (scheduler) parts.push(scheduler.includes(" ") ? `scheduler: ${scheduler}` : `s:${scheduler}`);
  if (seed) parts.push(`seed:${seed}`);
  if (clipSkip) parts.push(`clipSkip:${clipSkip}`);

  const metaLine = parts.join(" ");
  if (metaLine && extra) return `${metaLine}\n${extra}`;
  return metaLine || extra;
}

export function splitTextWithUrls(text: string): TextUrlSegment[] {
  if (!text) return [];
  const segments: TextUrlSegment[] = [];
  let lastIndex = 0;

  for (const match of text.matchAll(URL_RE)) {
    const start = match.index ?? 0;
    const rawUrl = match[0];
    if (start > lastIndex) {
      segments.push({ type: "text", value: text.slice(lastIndex, start) });
    }

    let cleanUrl = rawUrl;
    while (cleanUrl.length > 0 && /[.,;:!?)\]}]$/.test(cleanUrl)) {
      cleanUrl = cleanUrl.slice(0, -1);
    }

    if (cleanUrl) {
      segments.push({ type: "url", value: cleanUrl });
    }
    lastIndex = start + cleanUrl.length;
  }

  if (lastIndex < text.length) {
    segments.push({ type: "text", value: text.slice(lastIndex) });
  }

  return segments;
}
