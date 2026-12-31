export function AgamottoMark({ size = 28 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 32 32"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      aria-hidden="true"
      className="shrink-0"
    >
      <path
        d="M16 3L27 7.8V16.4C27 22.7 22.3 27.6 16 29.2C9.7 27.6 5 22.7 5 16.4V7.8L16 3Z"
        stroke="#B9A9FF"
        strokeWidth="1.4"
        fill="rgba(139, 120, 255, 0.1)"
      />
      <path
        d="M9.6 16.1C11.2 13.4 13.4 12.1 16 12.1C18.6 12.1 20.8 13.4 22.4 16.1C20.8 18.8 18.6 20.1 16 20.1C13.4 20.1 11.2 18.8 9.6 16.1Z"
        stroke="#F4F1F8"
        strokeWidth="1.35"
        strokeLinejoin="round"
      />
      <circle cx="16" cy="16.1" r="2.2" fill="#8B78FF" />
      <circle cx="16" cy="16.1" r="0.85" fill="#F4F1F8" />
    </svg>
  );
}
