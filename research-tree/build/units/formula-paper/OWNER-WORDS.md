# The owner's words for the formula paper (verbatim; they outrank every brief that names this file)

Copied byte for byte by line ranges from the state files that first recorded them; nothing added inside the quotes.

## 11 December 2026, asking for a formula (first recorded in research-tree/build/KIT-FORMULA-STATE.md)

> So that means that the number we have computed is very subjective to the changes we selected among those 900 changes. And since we know already that parallel speed up, everything has a formula, we should be able to compute our own speed up formula for this specific pipeline itself, which we can test and see and refine such that it gives an accurate result of what type of code changes, what type of things grant how much speed up and how much we have improved that from the baseline. That would give us something publishable as well. I think that's the missing piece in the puzzle that we've yet to actually build, because we're testing side again and again. Okay, if we do this, this happens. Do this, this happens. We need a formula, an arithmetic that explains this behavior of our pipeline. Does that require the whole pipeline to be built? What type of testing it requires? What happens, etc., etc. Now that's what I need you to think on and let me know.

> would it be better for a helper session to intensively learn how such formulas are made from scratch for pipelines and how they're proven etc then be tasked with making one for this such taht we can mathmatically map out behavior and be confident on the trustability of the results and map the curve on a graph

## 11 December 2026, on what matters, and the target (first recorded in research-tree/build/KIT-POSITIONS-STATE.md)

> Sure, this formula is good for this pipeline and accurately defines it with all the variables, etc. All of it in
> right place, and it doesn't fail at any values, etc. etc. And the point is that if we're measuring speed ups, then
> measure speeding up something where Claude Code session takes 10 seconds, then since the 10-second value is already
> very low, there is no point in speeding that up. Even if we do get a lot of gains, and we let's suppose
> hypothetically drop it to 2 seconds, then that would be more than 2 times the speed up, and we'd still get like how
> much, 8 seconds back. So that doesn't do much of anything at all. Only big time gains actually matter. If a job is
> going to run, or a development process is going to run for about an hour or more, and we finish it in half an hour,
> that's 30 minutes gained. So that's where the money is. So is it possible that you're focusing on the wrong part and
> you're not looking at it properly? You're focusing on things that already do not require speed up and don't really
> save us a ton of time. So that might be a problem. And since even though we're at the very good point of maximum of
> speeding things up, like by splitting the we take tokens fresh from the genome stuff and put positions on code, all
> of that stuff, and we split it up so much, and still we're not getting speed up. And you're saying that's mostly
> because the initial cost of it, the initial time it takes to set up that kit is why it doesn't get that speed up.
> But if we compare in terms of only plain Claude Code session and already set up kit, minusing out the upfront cost
> of setting that kit up, then what are the results? That's what actually matters. That would give us an idea of
> whether what we're building is working or not. Do you And the formula, if it is proper and good, well done, it would
> also provide us with insights on where the bottleneck it is, with on the point of the curve are we getting a
> problem, etc., etc. And this could be very helpful, and we could really advance onwards from here. understand?

> Yeah, and we should experiment with the formula to see if it holds up across all inputs of its variables, etc., so
> that since we could also publish it, and we also need to see where the current baseline of research it is, which we
> will have to beat to make it publishable in a good conference. And so that should be the target for now. And if our
> code bases do not have the level, are missing stuff that we need to test, I can have my teammate do what we are
> unable to do here. So yeah, so we should do whatever we can on this and move forward accordingly. So let me know how
> this would go.

## 11 December 2026, his correction of "formula paper"

> Wait, won't this formula be exclusive to the pipeline we've made and the pipeline as a whole, including the formula,
> would be published? What do you mean by formula paper in particular? This seems different from what I initially
> thought of. And yes, we could also take a look at if it is a law for a whole kind and not a description of our kit
> as well. So like we could expand on both of those, I suppose.

## 11 December 2026, his go

> ok So then start, I suppose, and do both. Start the work and we'll see where this goes, and I suppose we'll have to
> build the pipeline as well, I guess. So like let's just see where it goes. Start.

## How the proposing session read them (its reading, not his words)

What he had in mind is the pipeline as a whole published, with the formula as the part that explains and predicts it; the formula as a law for the whole kind of pipeline is a second thing he also wants looked at. Both are in scope. Only jobs that take a plain session an hour or more matter to him.
