import { useId } from "react";

export interface BrandWordmarkProps {
  label?: string;
  className?: string;
}

export function BrandWordmark({
  label = "ChemShield",
  className,
}: BrandWordmarkProps) {
  const gradId = useId();

  return (
    <svg
      className={className}
      viewBox="0 0 126 26"
      width="120"
      height="25"
      fill="none"
      role="img"
      aria-label={label}
      xmlns="http://www.w3.org/2000/svg"
    >
      <defs>
        <linearGradient id={gradId} x1="62" y1="4" x2="124" y2="22" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="#0284c7" />
          <stop offset="100%" stopColor="#0369a1" />
        </linearGradient>
      </defs>

      <g fill="#0f172a">
        <path d="M 13 4 H 4.2 L 2 6.2 V 17.8 L 4.2 20 H 13 V 17.6 H 4.9 L 4.4 17.1 V 6.9 L 4.9 6.4 H 11.5 L 13 4 Z" />
        <path d="M 16 5.4 L 17.4 4 H 18.4 V 9 H 23.8 L 26 11.2 V 20 H 23.6 V 11.8 L 23.1 11.3 H 18.4 V 20 H 16 Z" />
        <path
          fillRule="evenodd"
          d="M 31.2 9 H 36.8 L 39 11.2 V 15.3 H 31.4 V 17.3 L 31.8 17.7 H 38.6 L 37.3 20 H 31.2 L 29 17.8 V 11.2 Z M 31.4 11.2 V 13.3 H 36.6 V 11.5 L 36.3 11.2 Z"
        />
        <path d="M 42 9 H 55.8 L 58 11.2 V 20 H 55.7 V 11.8 L 55.2 11.3 H 51.1 V 20 H 48.8 V 11.3 H 44.3 V 20 H 42 Z" />
      </g>

      <g fill={`url(#${gradId})`}>
        <path d="M 64.2 4 H 73 L 71.5 6.4 H 64.9 L 64.4 6.9 V 10.4 L 64.9 10.9 H 70.8 L 73 13.1 V 17.8 L 70.8 20 H 62 L 63.5 17.6 H 70.1 L 70.6 17.1 V 13.7 L 70.1 13.2 H 64.2 L 62 11 V 6.2 Z" />
        <path d="M 76 5.4 L 77.4 4 H 78.4 V 9 H 83.8 L 86 11.2 V 20 H 83.6 V 11.8 L 83.1 11.3 H 78.4 V 20 H 76 Z" />
        <path d="M 89.5 10.2 L 90.7 9 H 92 V 20 H 89.5 Z" />
        <path d="M 90.75 3.1 L 92.5 5.6 L 90.75 7.4 L 89 5.6 Z" />
        <path
          fillRule="evenodd"
          d="M 97.2 9 H 102.8 L 105 11.2 V 15.3 H 97.4 V 17.3 L 97.8 17.7 H 104.6 L 103.3 20 H 97.2 L 95 17.8 V 11.2 Z M 97.4 11.2 V 13.3 H 102.6 V 11.5 L 102.3 11.2 Z"
        />
        <path d="M 108 5.4 L 109.4 4 H 110.5 V 20 H 108 Z" />
        <path
          fillRule="evenodd"
          d="M 121.1 4 H 122.2 L 123.5 5.3 V 20 H 115.7 L 113.5 17.8 V 11.2 L 115.7 9 H 121.1 Z M 115.9 11.3 V 17.3 L 116.3 17.7 H 121.1 V 11.3 Z"
        />
      </g>

      <path d="M 62 22.6 H 123.5 L 122 24 H 62 Z" fill="#0284c7" fillOpacity="0.28" />
    </svg>
  );
}
