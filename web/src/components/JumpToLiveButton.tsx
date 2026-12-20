// Shown while the reader has scrolled away from the live captions.
// It sits in a zero-height sticky slot at the end of the scroll area,
// so it never changes the transcript's scroll height.
export function JumpToLiveButton({ visible, label, onJump }: { visible: boolean; label: string; onJump: () => void }) {
  if (!visible) return null
  return (
    <div className="showcase-jump-to-live-slot">
      <button type="button" className="showcase-jump-to-live" onClick={onJump}>
        <span className="showcase-jump-to-live-dot" aria-hidden="true" />
        {label}
      </button>
    </div>
  )
}
