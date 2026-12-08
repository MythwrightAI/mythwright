// The zoom of a chart said and set in a box beside its zoom buttons (card 1060): what it is now, as a percentage of all
// it reaches, following every way it is zoomed (the buttons, the keys, a box drawn, the wheel, a pinch) and Reset;
// pressed, typed (with or without %) and Enter zooms about the middle of what is shown, Escape puts back what was there;
// the wheel over it zooms in (up) or out (down) a press of the buttons a notch, and the page is not scrolled by it.

import { useRef, useState } from 'preact/hooks';
import { levelSaid, levelTurned, levelTyped } from '../chartlevel.ts';
import { wheelPixels } from '../chartzoom.ts';

export function ZoomLevel({ level, onLevel, onPress }: { level: number; onLevel: (level: number) => void; onPress: (zoomIn: boolean) => void }) {
  // What is being typed, from the box's being pressed until Enter or Escape; nothing while it says the zoom.
  const [typing, setTyping] = useState<string | null>(null);
  const [wrong, setWrong] = useState(false);
  const turned = useRef(0);
  const said = levelSaid(level);
  return (
    <input
      type="text"
      inputMode="decimal"
      class="chart-level"
      data-wrong={wrong ? '' : undefined}
      aria-label={`Zoom, ${Math.round(level)} percent`}
      title={wrong ? 'A zoom is a percentage: a number more than nothing, as 150 or 150%' : 'Zoom: type a percentage and Enter, or turn the wheel over it'}
      value={typing ?? said}
      onFocus={(event) => {
        setTyping(said);
        event.currentTarget.select();
      }}
      onInput={(event) => {
        setTyping(event.currentTarget.value);
        setWrong(false);
      }}
      onBlur={() => {
        setTyping(null);
        setWrong(false);
      }}
      onKeyDown={(event) => {
        if (event.key === 'Escape') {
          // Put back what was there, and nothing else of the page is closed by it.
          event.stopPropagation();
          setTyping(said);
          setWrong(false);
          event.currentTarget.select();
        } else if (event.key === 'Enter') {
          event.preventDefault();
          const wanted = levelTyped(event.currentTarget.value);
          if (wanted === null) return setWrong(true);
          onLevel(wanted);
          setTyping(null);
          setWrong(false);
          event.currentTarget.blur();
        }
      }}
      onWheel={(event) => {
        event.preventDefault();
        const { presses, kept } = levelTurned(turned.current, wheelPixels(event.deltaY, event.deltaMode));
        turned.current = kept;
        for (let one = 0; one < Math.abs(presses); one++) onPress(presses > 0);
        if (presses !== 0) setTyping(null);
      }}
    />
  );
}
