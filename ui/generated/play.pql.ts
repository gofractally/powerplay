// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export type PlayVariables = Record<string, never>;

/** The data of the answer: what `read` gives as `data`. */
export interface PlayData {
  /**
   * What mining runs by: the token and the pot of a round opened from
   * now on, the newest round, and the fixed figures of a window. Null:
   * mining has not been started.
   */
  state: {
    /** The token a round opened from now on is paid in. */
    token: number;
    /** What that token is called. */
    label: string;
    /** Its decimal places. */
    precision: number;
    /** What a round opened from now on shares among its wins. */
    pot: bigint;
    /** The window of the newest round; 0: no round was opened yet. */
    newest: number;
    /**
     * The seconds of a window: window `n` begins `n * windowSeconds`
     * seconds after 1970. Derived (fixed).
     */
    windowSeconds: number;
    /** The wins a round's difficulty is steered to. Derived (fixed). */
    targetWins: number;
    /** The most wins one `submit` carries. Derived (fixed). */
    maxBatch: number;
  } | null;
  /**
   * The newest round the chain has opened and the round of the window
   * before it, newest first: null in its place where that window has
   * no round (none was opened, or it is paid and nothing is kept of
   * it). Empty: mining has not been started, or no round was opened
   * yet. It changes when the service says a round was opened: the
   * asker names no window and needs no clock.
   */
  latest: ({
    window: number;
    /** The round's seed (32 bytes): its program is made from it. */
    seed: Uint8Array;
    /** A try wins if its digest begins with this many zero bits. */
    difficulty: number;
    /**
     * The SHA-256 of the round's program (32 bytes): what a program
     * made from the seed is compared with before it is run.
     */
    program: Uint8Array;
    /** The token the round's pot is in. */
    token: number;
    /** What the round shares among its wins: fixed when it opened. */
    pot: bigint;
    /** The weight of every win taken so far, and their count. */
    weight: bigint;
    wins: number;
    /** Whose win that is; empty before the first. */
    finder: string;
    /** When the round's window begins, in seconds since 1970. Derived. */
    opensAt: bigint;
    /**
     * From when the round takes no more wins: the end of the window
     * after its own. Derived.
     */
    closesAt: bigint;
    /**
     * What the signed-in person holds in the round. Null: nothing, or
     * nobody is signed in.
     */
    mine: {
      /** The weight of the person's wins in the round. */
      weight: bigint;
      /**
       * The least nonce the person's next win in the round may have: one
       * more than their last. With the wins the person sent that the
       * chain has not yet said, where there are any.
       */
      next: bigint;
      /**
       * What the weight is paid of the round's pot as the round stands:
       * the pot by `weight` over the weight of all the round's wins,
       * rounded down. It falls as others win, until the round takes no
       * more wins. Derived.
       */
      share: bigint;
      /**
       * The wins the person sent that the chain has not yet said: their
       * count. Their weight is not in `weight` or `share` until it has.
       * Derived.
       */
      sending: number;
    } | null;
  } | null)[];
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(playArtifact, { scalars })`). */
export const playArtifact =
  "cHFsYQFCAAAAcAEAAB0AAAAAEAgAAAABAAIAAwAEAAUABgAHAAIQEQAAAAEAAgADAAQABQAGAAcACQAKAAsADBAEAAEAAgAEAAUAVpNk5d+EwYW4BAAAeyJrIjpbInN0YXRlIiwidG9rZW4iLCJsYWJlbCIsInByZWNpc2lvbiIsInBvdCIsIm5ld2VzdCIsIndpbmRvd1NlY29uZHMiLCJ0YXJnZXRXaW5zIiwibWF4QmF0Y2giLCJsYXRlc3QiLCJ3aW5kb3ciLCJzZWVkIiwiZGlmZmljdWx0eSIsInByb2dyYW0iLCJ0b2tlbiIsInBvdCIsIndlaWdodCIsIndpbnMiLCJmaW5kZXIiLCJvcGVuc0F0IiwiY2xvc2VzQXQiLCJtaW5lIiwid2VpZ2h0IiwibmV4dCIsInNoYXJlIiwic2VuZGluZyJdLCJ1IjpbMCwyLDMsNCw1LDYsNyw4LDksMTAsMTIsMTMsMTQsMTUsMTYsMTcsMTgsMTksMjAsMjEsMjIsMjMsMjUsMjYsMjcsMjhdLCJwIjpbNyw1LDgsOSw5LDksMTAsOSwxMSw5LDEyLDksMTMsOSwxNCw5LDE1LDksMTcsNSwxOCw5LDE5LDksMjAsOSwyMSw5LDIyLDksMjMsOSwyNCw5LDI1LDksMjYsOSwyNyw5LDI4LDksMjksOSwzMCwxMywzMSwxMywzMiwxMywzMywxM10sInYiOltdLCJuIjpbeyJrIjoiciIsInciOjQsIm0iOltbInN0YXRlIiwxLC0xLDFdLFsibGF0ZXN0Iiw3LC0xLDBdXSwiaCI6MX0seyJrIjoibyIsInQiOjJ9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJ0b2tlbiIsMyw0LDBdLFsibGFiZWwiLDQsLTEsMF0sWyJwcmVjaXNpb24iLDUsMSwwXSxbInBvdCIsNiw4LDBdLFsibmV3ZXN0IiwzLDQsMF0sWyJ3aW5kb3dTZWNvbmRzIiwzLDQsMF0sWyJ0YXJnZXRXaW5zIiwzLDQsMF0sWyJtYXhCYXRjaCIsMyw0LDBdXSwiaCI6MX0seyJrIjoiaSIsInMiOjR9LHsiayI6InMifSx7ImsiOiJpIiwicyI6MX0seyJrIjoiaSIsInMiOjh9LHsiayI6ImwiLCJ0Ijo4LCJ3Ijo0LCJmIjotMX0seyJrIjoibyIsInQiOjl9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJ3aW5kb3ciLDMsNCwwXSxbInNlZWQiLDEwLC0xLDBdLFsiZGlmZmljdWx0eSIsNSwxLDBdLFsicHJvZ3JhbSIsMTAsLTEsMF0sWyJ0b2tlbiIsMyw0LDBdLFsicG90Iiw2LDgsMF0sWyJ3ZWlnaHQiLDYsOCwwXSxbIndpbnMiLDMsNCwwXSxbImZpbmRlciIsNCwtMSwwXSxbIm9wZW5zQXQiLDYsOCwwXSxbImNsb3Nlc0F0Iiw2LDgsMF0sWyJtaW5lIiwxMSwtMSwxXV0sImgiOjF9LHsiayI6InkifSx7ImsiOiJvIiwidCI6MTJ9LHsiayI6InIiLCJ3IjoxLCJtIjpbWyJ3ZWlnaHQiLDYsOCwwXSxbIm5leHQiLDYsOCwwXSxbInNoYXJlIiw2LDgsMF0sWyJzZW5kaW5nIiwzLDQsMF1dLCJoIjoxfV0sImQiOjAsImgiOjUxMDA2MTE0Nn0=";

/**
 * The query, prepared:
 *
 *     # What mining runs by, and the newest round the chain has opened with the
 *     # round of the window before it (a round takes wins through the window
 *     # after its own), each with what the person holds in it. The page names
 *     # no window and reads no clock for this: the plugin says which rounds are
 *     # the newest, as the chain says them.
 *     {
 *         state {
 *             token
 *             label
 *             precision
 *             pot
 *             newest
 *             windowSeconds
 *             targetWins
 *             maxBatch
 *         }
 *         latest {
 *             window
 *             seed
 *             difficulty
 *             program
 *             token
 *             pot
 *             weight
 *             wins
 *             finder
 *             opensAt
 *             closesAt
 *             mine {
 *                 weight
 *                 next
 *                 share
 *                 sending
 *             }
 *         }
 *     }
 */
export const playQuery: PqlTypedQuery<PlayVariables, PlayData> = /* @__PURE__ */ pqlQuery(playArtifact);
