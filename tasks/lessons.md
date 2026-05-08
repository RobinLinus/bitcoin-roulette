# Lessons

- When the user asks to integrate an external system, do not stop at configuration/status plumbing. Implement at least one real end-to-end operation against the external system, expose its result through the app, and verify it through the UI.
- When building an automatic happy-path UX, verify losing as well as winning outcomes and do not let partial settlement responses overwrite preview/accounting panels with zero/default values.
- When randomness is represented indirectly, verify repeated rounds produce varied outcomes; random bytes do not matter if the encoded share/length is still fixed.
- For two-party randomness, verify both parties rotate their committed share per round; varying only the browser/player share leaves the casino side as a predictable demo constant.
- For consumer casino UX, hide protocol mechanics by default; expose them as fairness, history, and recovery tools rather than making commitments, preimages, transaction templates, or channel jargon part of normal play.
