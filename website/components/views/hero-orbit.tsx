const rings = [
  [258, 106, -51, "#9474BE", .31],
  [313, 133, 23, "#B697E0", .45],
  [325, 147, -22, "#CEB3FB", .56],
] as const;

const nodes = [
  [2, 35, 20, 0],
  [2, 141, 20, 1],
  [1, 225, 28, 1],
  [1, 47, 28, 1],
  [0, 167, 34, 1],
] as const;

export function HeroOrbit() {
  return (
    <svg className="pulse-orbit-art" viewBox="53 33 750 503" aria-hidden="true">
      <defs>
        <radialGradient id="quay-lime-halo">
          <stop stopColor="#b5ff24" stopOpacity=".53" />
          <stop offset="1" stopColor="#b5ff24" stopOpacity="0" />
        </radialGradient>
        <radialGradient id="quay-lavender-halo">
          <stop stopColor="#bd8ffc" stopOpacity=".42" />
          <stop offset="1" stopColor="#bd8ffc" stopOpacity="0" />
        </radialGradient>
        <linearGradient id="quay-lime-tail" x1="0" x2="1">
          <stop stopColor="#b5ff24" stopOpacity="0" />
          <stop offset="1" stopColor="#d5ff85" />
        </linearGradient>
      </defs>
      {rings.map(([rx, ry, angle, stroke, opacity]) => (
        <ellipse key={angle} cx="432" cy="284" rx={rx} ry={ry}
          transform={`rotate(${angle} 432 284)`}
          fill="none" stroke={stroke} opacity={opacity} strokeWidth="1.4" />
      ))}
      {nodes.map(([ring, phase, period, secondary], index) => {
        const [rx, ry, angle] = rings[ring];
        const t = phase * Math.PI / 180;
        const q = angle * Math.PI / 180;
        const x = 432 + rx * Math.cos(t) * Math.cos(q) - ry * Math.sin(t) * Math.sin(q);
        const y = 284 + rx * Math.cos(t) * Math.sin(q) + ry * Math.sin(t) * Math.cos(q);
        const dx = -rx * Math.sin(t) * Math.cos(q) - ry * Math.cos(t) * Math.sin(q);
        const dy = -rx * Math.sin(t) * Math.sin(q) + ry * Math.cos(t) * Math.cos(q);
        return (
          <g key={index} data-orbit-node={`${rx},${ry},${angle},${phase},${period}`}
            transform={`translate(${x.toFixed(2)} ${y.toFixed(2)}) rotate(${(Math.atan2(dy, dx) * 180 / Math.PI).toFixed(2)})`}>
            {secondary === 0 && <path d="M-52 4Q-25 0 0 0" fill="none" stroke="url(#quay-lime-tail)" strokeWidth="2.4" strokeLinecap="round" />}
            <circle r={secondary ? 16 : 28} fill={secondary ? "url(#quay-lavender-halo)" : "url(#quay-lime-halo)"} />
            <circle r={secondary ? 5.5 : 8} fill="#231633" stroke={secondary ? "#dabfff" : "#d5ff85"} strokeWidth="1.2" />
            <circle r={secondary ? 1.8 : 3} fill={secondary ? "#dabfff" : "#d5ff85"} />
          </g>
        );
      })}
    </svg>
  );
}
