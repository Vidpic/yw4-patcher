export type State = 'waiting' | 'ready' | 'current' | 'done' | 'wrong';

export interface Step {
  name: string;
  state: State;
  /** can be clicked */
  open: boolean;
  reached: boolean;
}
