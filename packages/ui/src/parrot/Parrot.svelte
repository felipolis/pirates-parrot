<!--
  The Pirate's Parrot mascot. Every skin is one sheet of eight square poses,
  four per row, with the feet at the same spot in all of them:

    at rest      eyes closed    talking      thinking
    happy        sorry          asleep       waving

  The first three differ only in the face, so switching between them blinks and
  talks. One sheet means a pose never flashes while it loads.
-->
<script lang="ts">
  import type { Mood } from './mood';
  import type { ParrotSkin } from './skins';

  interface Props {
    skin: ParrotSkin;
    mood?: Mood;
    /** Microphone loudness in 0..1, used while listening. */
    level?: number;
    size?: number;
  }

  let { skin, mood = 'idle', level = 0, size = 80 }: Props = $props();

  type Pose = 'rest' | 'talk' | 'think' | 'happy' | 'sorry' | 'sleep' | 'wave';

  /** Column and row of each pose in the sheet. */
  const CELLS: Record<Pose, readonly [number, number]> = {
    rest: [0, 0],
    talk: [2, 0],
    think: [3, 0],
    happy: [0, 1],
    sorry: [1, 1],
    sleep: [2, 1],
    wave: [3, 1],
  };

  const POSES: Record<Mood, Pose> = {
    idle: 'rest',
    listening: 'rest',
    thinking: 'think',
    happy: 'happy',
    sorry: 'sorry',
    sleeping: 'sleep',
    waving: 'wave',
  };

  /** The voice level from which the beak opens. */
  const TALKING_LEVEL = 0.2;

  const pose = $derived(mood === 'listening' && level >= TALKING_LEVEL ? 'talk' : POSES[mood]);
  const cell = $derived(CELLS[pose]);
</script>

<span
  class="parrot {mood}"
  class:floats={skin.floats}
  style:width="{size}px"
  style:height="{size}px"
  role="img"
  aria-label={skin.name}
>
  <span
    class="pose"
    class:blinks={pose === 'rest'}
    style:background-image="url({skin.sheet})"
    style:background-position="{(cell[0] * 100) / 3}% {cell[1] * 100}%"
  ></span>
</span>

<style>
  .parrot {
    display: block;
    flex: none;
  }

  .pose {
    display: block;
    width: 100%;
    height: 100%;
    background-size: 400% 200%;
    transform-origin: 50% 94%;
    animation: breathe 3.4s ease-in-out infinite;
  }

  /* Both animations run at once; the blink only swaps the picture. */
  .blinks {
    animation:
      breathe 3.4s ease-in-out infinite,
      blink 4.8s step-end infinite;
  }

  .floats .pose {
    animation: float 3.8s ease-in-out infinite;
  }

  .floats .blinks {
    animation:
      float 3.8s ease-in-out infinite,
      blink 4.8s step-end infinite;
  }

  .listening .pose {
    animation: sway 2.2s ease-in-out infinite;
  }

  .thinking .pose {
    animation: ponder 1.6s ease-in-out infinite;
  }

  .happy .pose {
    animation: hop 560ms cubic-bezier(0.3, 0.7, 0.4, 1) 2;
  }

  .sorry .pose {
    animation: shake 420ms ease-in-out 2;
  }

  .sleeping .pose {
    animation: breathe 5.2s ease-in-out infinite;
  }

  .waving .pose {
    animation: wave 1.3s ease-in-out infinite;
  }

  @keyframes breathe {
    50% {
      transform: scale(1.015, 0.98);
    }
  }

  @keyframes float {
    50% {
      transform: translateY(-5%);
    }
  }

  /*
    The eyes-closed pose sits right after the one at rest. Played in steps: in
    between, the sheet would slide sideways and the parrot would jolt.
  */
  @keyframes blink {
    0%,
    99% {
      background-position-x: 0%;
    }
    96% {
      background-position-x: 33.3333%;
    }
  }

  @keyframes sway {
    0%,
    100% {
      transform: rotate(-3deg);
    }
    50% {
      transform: rotate(3deg);
    }
  }

  @keyframes ponder {
    50% {
      transform: rotate(-2.5deg);
    }
  }

  @keyframes hop {
    0%,
    100% {
      transform: scale(1.06, 0.92);
    }
    45% {
      transform: translateY(-9%) scale(0.97, 1.04);
    }
  }

  @keyframes shake {
    25% {
      transform: translateX(-3%);
    }
    75% {
      transform: translateX(3%);
    }
  }

  @keyframes wave {
    0%,
    100% {
      transform: rotate(-2deg);
    }
    50% {
      transform: rotate(3deg);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .parrot .pose {
      animation: none;
    }
  }
</style>
