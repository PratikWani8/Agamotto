export function AgamottoMark({ size = 28 }: { size?: number }) {
  return (
    <img
      src="/agamotto_logo.png"
      alt="Agamotto logo"
      width={size}
      height={size}
      className="shrink-0 object-contain"
    />
  );
}
