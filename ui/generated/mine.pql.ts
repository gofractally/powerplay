// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export type MineVariables = Record<string, never>;

/** The data of the answer: what `read` gives as `data`. */
export interface MineData {
  /**
   * The signed-in person's own: what they have earned and is not yet
   * paid, what they hold in rounds not yet credited to them, and all
   * they were ever paid. It fails with `not-signed-in` if nobody is
   * signed in.
   */
  me: {
    /** The signed-in account. */
    account: string;
    /**
     * The account as the number a try is made for (the 8 bytes of a
     * ticket). Derived.
     */
    number: bigint;
    /** The token of `earned`; 0 where nothing is earned. */
    token: number;
    /** What was credited to the person and is not yet paid to them. */
    earned: bigint;
    /**
     * All the person has ever been paid, a row a token, the lowest
     * token first: the first 8 of them. What is earned or held and not
     * yet paid is not in it.
     */
    paid: {
      token: number;
      /** In the token's smallest units. */
      amount: bigint;
    }[];
    /**
     * What the person holds in rounds not yet credited, oldest round
     * first: the first 32 of them.
     */
    rounds: {
      window: number;
      /** The weight of the person's wins in the round. */
      weight: bigint;
      /** The token the round's pot is in. */
      token: number;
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
      /**
       * From when the round takes no more wins, in seconds since 1970:
       * the end of the window after its own. Derived.
       */
      closesAt: bigint;
      /**
       * The chain has said the round takes no more wins: a round two or
       * more windows later was opened. False says only that the chain has
       * not said so yet (while nobody opens a round nothing says it); the
       * service judges a `collect` at its own block's time either way.
       * Derived.
       */
      closed: boolean;
    }[];
    /**
     * There may be more such rounds than `rounds` lists: they show as
     * the listed ones are credited. Derived.
     */
    more: boolean;
    /**
     * The person asked to be paid (`collect`) and the chain has not yet
     * said so. Derived.
     */
    collecting: boolean;
  } | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(mineArtifact, { scalars })`). */
export const mineArtifact =
  "cHFsYQEyAAAAcAEAABUAAAADEBMAAAABAAIAAwAEEAIAAAABAAUQBwAAAAEAAwAEAAUABgAHAAYABwBZI0pT+gAt+IIDAAB7ImsiOlsibWUiLCJhY2NvdW50IiwibnVtYmVyIiwidG9rZW4iLCJlYXJuZWQiLCJwYWlkIiwidG9rZW4iLCJhbW91bnQiLCJyb3VuZHMiLCJ3aW5kb3ciLCJ3ZWlnaHQiLCJ0b2tlbiIsInNoYXJlIiwic2VuZGluZyIsImNsb3Nlc0F0IiwiY2xvc2VkIiwibW9yZSIsImNvbGxlY3RpbmciXSwidSI6WzAsMiwzLDQsNSw2LDgsOSwxMCwxMiwxMywxNCwxNSwxNiwxNywxOCwxOSwyMF0sInAiOls2LDUsNyw5LDgsOSw5LDksMTAsOSwxMSw5LDEyLDEzLDEzLDEzLDE1LDksMTYsMTMsMTcsMTMsMTgsMTMsMTksMTMsMjAsMTMsMjEsMTMsMjIsMTMsMjQsOSwyNSw5XSwidiI6W10sIm4iOlt7ImsiOiJyIiwidyI6NCwibSI6W1sibWUiLDEsLTEsMV1dLCJoIjoxfSx7ImsiOiJvIiwidCI6Mn0seyJrIjoiciIsInciOjQsIm0iOltbImFjY291bnQiLDMsLTEsMF0sWyJudW1iZXIiLDQsOCwwXSxbInRva2VuIiw1LDQsMF0sWyJlYXJuZWQiLDQsOCwwXSxbInBhaWQiLDYsLTEsMF0sWyJyb3VuZHMiLDgsLTEsMF0sWyJtb3JlIiwxMCwxLDBdLFsiY29sbGVjdGluZyIsMTAsMSwwXV0sImgiOjF9LHsiayI6InMifSx7ImsiOiJpIiwicyI6OH0seyJrIjoiaSIsInMiOjR9LHsiayI6ImwiLCJ0Ijo3LCJ3Ijo0LCJmIjotMX0seyJrIjoiciIsInciOjEsIm0iOltbInRva2VuIiw1LDQsMF0sWyJhbW91bnQiLDQsOCwwXV0sImgiOjF9LHsiayI6ImwiLCJ0Ijo5LCJ3Ijo0LCJmIjotMX0seyJrIjoiciIsInciOjEsIm0iOltbIndpbmRvdyIsNSw0LDBdLFsid2VpZ2h0Iiw0LDgsMF0sWyJ0b2tlbiIsNSw0LDBdLFsic2hhcmUiLDQsOCwwXSxbInNlbmRpbmciLDUsNCwwXSxbImNsb3Nlc0F0Iiw0LDgsMF0sWyJjbG9zZWQiLDEwLDEsMF1dLCJoIjoxfSx7ImsiOiJiIn1dLCJkIjowLCJoIjo1MTAwNjExNDZ9";

/**
 * The query, prepared:
 *
 *     # The signed-in person's own: what is earned and not yet paid, all they
 *     # were ever paid, and what they hold in rounds not yet credited, with
 *     # when each round closes and whether the chain has said it has. Asked
 *     # only while somebody is signed in (it fails for nobody).
 *     {
 *         me {
 *             account
 *             number
 *             token
 *             earned
 *             paid {
 *                 token
 *                 amount
 *             }
 *             rounds {
 *                 window
 *                 weight
 *                 token
 *                 share
 *                 sending
 *                 closesAt
 *                 closed
 *             }
 *             more
 *             collecting
 *         }
 *     }
 */
export const mineQuery: PqlTypedQuery<MineVariables, MineData> = /* @__PURE__ */ pqlQuery(mineArtifact);
