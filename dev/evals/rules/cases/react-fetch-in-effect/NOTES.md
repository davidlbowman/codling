# react-fetch-in-effect

Marked: the first line of an effect that reads data from a server, directly or through a function it calls, whatever
the client is (fetch, axios, ky, supabase, graphql-request, XMLHttpRequest, a client of our own). Being careful about
aborting or stale answers does not make it fine, because the sentence asks for one place.

Not marked: queries by a data library or a server component, requests in event handlers, sockets the server pushes to,
and functions that only sound like fetching.

Argued about (`//?`):
- test/TrackMap: awaits a promise that somebody else started.
- test/VisitBeacon: sends and never reads, so there is nothing to cache or race. The sentence is about loading.
- test/useResource (in home): one place, but it is neither a framework nor a data library.
