import './ProgressBar.css';

interface ProgressBarProps {
  label: string;
  percent?: number;
}

export function ProgressBar({ label, percent }: ProgressBarProps) {
  const value = percent === undefined ? undefined : Math.max(0, Math.min(100, percent));

  return (
    <div className="ml-progress">
      <div
        className="ml-progress__track"
        role="progressbar"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={value}
      >
        {value !== undefined && <div style={{ width: `${value}%` }} />}
      </div>
      {value !== undefined && <span aria-hidden="true">{value}%</span>}
    </div>
  );
}
