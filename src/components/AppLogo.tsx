export function AppLogo({ className = 'h-7 w-7' }: { className?: string }) {
  return (
    <svg
      viewBox="0 0 36 36"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={className}
      aria-hidden="true"
    >
      <rect width="36" height="36" rx="9" fill="#0F172A" />
      <path
        d="M11 26L18 9.5L25 26"
        stroke="#F8FAFC"
        strokeWidth="2.4"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <path d="M13.6 20.5H22.4" stroke="#60A5FA" strokeWidth="2.2" strokeLinecap="round" />
      <circle cx="26.5" cy="10.5" r="2.5" fill="#3B82F6" />
    </svg>
  );
}
