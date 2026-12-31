export interface TagColorOption {
  value: string;
  label: string;
  badgeClass: string;
  selectedChipClass: string;
  dotClass: string;
  rowTintClass: string;
  rowBorderClass: string;
}

export const TAG_COLORS: TagColorOption[] = [
  {
    value: "blue",
    label: "Azul",
    badgeClass:
      "border-blue-500/30 bg-blue-500/12 text-blue-700 dark:border-blue-400/30 dark:bg-blue-400/15 dark:text-blue-300",
    selectedChipClass:
      "border-blue-500 bg-blue-500/20 text-blue-800 shadow-xs ring-1 ring-blue-500/30 dark:border-blue-400 dark:bg-blue-500/28 dark:text-blue-100",
    dotClass: "bg-blue-500",
    rowTintClass:
      "border-l-2 border-blue-500/70 bg-blue-500/8 hover:bg-blue-500/14 dark:bg-blue-500/10 dark:hover:bg-blue-500/18",
    rowBorderClass: "border-l-2 border-blue-500/80",
  },
  {
    value: "green",
    label: "Verde",
    badgeClass:
      "border-emerald-500/30 bg-emerald-500/12 text-emerald-700 dark:border-emerald-400/30 dark:bg-emerald-400/15 dark:text-emerald-300",
    selectedChipClass:
      "border-emerald-500 bg-emerald-500/20 text-emerald-800 shadow-xs ring-1 ring-emerald-500/30 dark:border-emerald-400 dark:bg-emerald-500/28 dark:text-emerald-100",
    dotClass: "bg-emerald-500",
    rowTintClass:
      "border-l-2 border-emerald-500/70 bg-emerald-500/8 hover:bg-emerald-500/14 dark:bg-emerald-500/10 dark:hover:bg-emerald-500/18",
    rowBorderClass: "border-l-2 border-emerald-500/80",
  },
  {
    value: "red",
    label: "Rojo",
    badgeClass:
      "border-rose-500/30 bg-rose-500/12 text-rose-700 dark:border-rose-400/30 dark:bg-rose-400/15 dark:text-rose-300",
    selectedChipClass:
      "border-rose-500 bg-rose-500/20 text-rose-800 shadow-xs ring-1 ring-rose-500/30 dark:border-rose-400 dark:bg-rose-500/28 dark:text-rose-100",
    dotClass: "bg-rose-500",
    rowTintClass:
      "border-l-2 border-rose-500/70 bg-rose-500/8 hover:bg-rose-500/14 dark:bg-rose-500/10 dark:hover:bg-rose-500/18",
    rowBorderClass: "border-l-2 border-rose-500/80",
  },
  {
    value: "purple",
    label: "Morado",
    badgeClass:
      "border-purple-500/30 bg-purple-500/12 text-purple-700 dark:border-purple-400/30 dark:bg-purple-400/15 dark:text-purple-300",
    selectedChipClass:
      "border-purple-500 bg-purple-500/20 text-purple-800 shadow-xs ring-1 ring-purple-500/30 dark:border-purple-400 dark:bg-purple-500/28 dark:text-purple-100",
    dotClass: "bg-purple-500",
    rowTintClass:
      "border-l-2 border-purple-500/70 bg-purple-500/8 hover:bg-purple-500/14 dark:bg-purple-500/10 dark:hover:bg-purple-500/18",
    rowBorderClass: "border-l-2 border-purple-500/80",
  },
  {
    value: "yellow",
    label: "Amarillo",
    badgeClass:
      "border-amber-500/35 bg-amber-500/15 text-amber-800 dark:border-amber-400/30 dark:bg-amber-400/15 dark:text-amber-300",
    selectedChipClass:
      "border-amber-500 bg-amber-500/25 text-amber-900 shadow-xs ring-1 ring-amber-500/35 dark:border-amber-400 dark:bg-amber-500/28 dark:text-amber-100",
    dotClass: "bg-amber-400",
    rowTintClass:
      "border-l-2 border-amber-500/70 bg-amber-500/8 hover:bg-amber-500/14 dark:bg-amber-500/10 dark:hover:bg-amber-500/18",
    rowBorderClass: "border-l-2 border-amber-500/80",
  },
  {
    value: "cyan",
    label: "Cian",
    badgeClass:
      "border-cyan-500/30 bg-cyan-500/12 text-cyan-700 dark:border-cyan-400/30 dark:bg-cyan-400/15 dark:text-cyan-300",
    selectedChipClass:
      "border-cyan-500 bg-cyan-500/20 text-cyan-800 shadow-xs ring-1 ring-cyan-500/30 dark:border-cyan-400 dark:bg-cyan-500/28 dark:text-cyan-100",
    dotClass: "bg-cyan-500",
    rowTintClass:
      "border-l-2 border-cyan-500/70 bg-cyan-500/8 hover:bg-cyan-500/14 dark:bg-cyan-500/10 dark:hover:bg-cyan-500/18",
    rowBorderClass: "border-l-2 border-cyan-500/80",
  },
  {
    value: "orange",
    label: "Naranja",
    badgeClass:
      "border-orange-500/30 bg-orange-500/12 text-orange-700 dark:border-orange-400/30 dark:bg-orange-400/15 dark:text-orange-300",
    selectedChipClass:
      "border-orange-500 bg-orange-500/20 text-orange-800 shadow-xs ring-1 ring-orange-500/30 dark:border-orange-400 dark:bg-orange-500/28 dark:text-orange-100",
    dotClass: "bg-orange-500",
    rowTintClass:
      "border-l-2 border-orange-500/70 bg-orange-500/8 hover:bg-orange-500/14 dark:bg-orange-500/10 dark:hover:bg-orange-500/18",
    rowBorderClass: "border-l-2 border-orange-500/80",
  },
  {
    value: "gray",
    label: "Gris",
    badgeClass:
      "border-slate-500/30 bg-slate-500/12 text-slate-700 dark:border-slate-400/30 dark:bg-slate-400/15 dark:text-slate-300",
    selectedChipClass:
      "border-slate-500 bg-slate-500/22 text-slate-900 shadow-xs ring-1 ring-slate-500/30 dark:border-slate-400 dark:bg-slate-500/30 dark:text-slate-100",
    dotClass: "bg-slate-400",
    rowTintClass:
      "border-l-2 border-slate-500/65 bg-slate-500/8 hover:bg-slate-500/14 dark:bg-slate-500/10 dark:hover:bg-slate-500/18",
    rowBorderClass: "border-l-2 border-slate-500/75",
  },
];

const colorLookup = new Map(TAG_COLORS.map((c) => [c.value, c]));

export function getTagColorStyle(color?: string | null): TagColorOption {
  const key = (color ?? "blue").toLowerCase();
  if (key === "slate") return colorLookup.get("gray") ?? TAG_COLORS[0];
  return colorLookup.get(key) ?? TAG_COLORS[0];
}
