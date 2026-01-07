# Package `cache-sim`

A simple example to demonstrate basic caching for async remote operation.

## Problem

In this example there is some service which provides a *create* and a *get*
operation. The *create* operation is asynchronous and has a time distribution
that has P50..P90 within a reasonable time but P99 is a long tail. Both
operations are called from a UI with a waiting user and the experience should
be able to tell the user that the create operation is still pending in a
persistent manner, for any session, and from any client.

## Solution

The solution to this is a relatively simple cache, in this case the cache key
is the identifier associated with the request, and the value is the expiration
time. This simple interface can be used with server-side web frameworks with
a persistent hash-map, or for separation of concerns and scale with a more
robust distributed cache such as [memcached](https://memcached.org),
[Redis](https://redis.io), or AWS [ElastiCache](https://aws.amazon.com/elasticache/).

When the user initiates the create operation the associated key is retrieved
(`get_current_uuid`) and passed into `make_a_thing`. This returns no data as
there is no expectation of a response value other than success/failure.

```rust
let thing_id = get_current_uuid();

make_a_thing(thing_id)?;
```

A side-effect of the `make_a_thing` function is the addition of a cache entry
with some default/initial Time-to-Live (TTL) used to create an expiration time.
At this point the UI can display it's *pending* message. In our example the
`make_a_thing` function looks like this:

```rust
let request = ThingRequest::default();
match server::post(id, request) {
    Ok(_) => {
        cache::set_for(id)
    }
    Err(e) => Err(e),
}
```

On later UI actions the `get_a_thing` can be used to retrieve the created thing.
However, the server will return an empty object if the create operation has not
yet completed. The following demonstrates the call with retries on *soft* errors.

```rust
let mut retry = FixedRetryCountPolicy::default().with_max_retry_count(10);
while retry.again() {
    match get_a_thing(&id) {
        Ok(obj) => return Ok(obj),
        Err(e) => {
            if retry.retry_on(e) {
                retry.record();
            } else {
                return Err(e);
            }
        }
    }
}
Err(Error::other("Retry count exceeded"))
```

The loop above can be simply modified to make it a blocking operation by treating
the return value `None` (the empty object) a signal to retry, adding a delay into
the retry policy; in this case a random value between 500ms and 4000ms.

```rust
let mut retry = RetryWithDelayPolicy::default()
    .with_policy(FixedRetryCountPolicy::default().with_max_retry_count(10))
    .with_delay(DurationPolicy::random(
        Duration::from_millis(500)..Duration::from_millis(4000),
    ));
while retry.again() {
    match get_a_thing(&id) {
        Ok(Some(thing)) => {
            return Ok(thing);
        }
        Ok(None) => {
            retry.record();
        }
        Err(e) => {
            if retry.retry_on(e) {
                retry.record();
            } else {
                return Err(e);
            }
        }
    }
}
Err(Error::other("Retry count exceeded"))
```

Note that `retry_on` is used to identify those errors that require a retry such
as timeouts from those that should cause the loop to exit. See the section
[retry policies](#retry-policies) for more information on retry and delay
policies.

### Make a Thing

The core of this function is shown below; if the call to `post` is successful we
simply set the cache and return.

```rust
let request = ThingRequest::default();
match server::post(id, request) {
    Ok(_) => {
        cache::set_for(id)?;
        Ok(())
    }
    Err(e) => Err(e),
}
```

The important part is here within `get_a_thing`, namely the reset of the cache if
the server indicates that the creation is not complete. This simple reset of the
cache could use more complex logic to set the TTL on the cache but that would
require understanding the probability distribution of completion times in more
details. For thoughts on this problem, see the section [cache hints](#cache-hints).

### Get a Thing

```rust
if cache::has_expired_for(id)? {
    let thing = server::get(*id)?;
    if thing.is_empty() {
        cache::set_for(*id)?;
        Ok(None)
    } else {
        cache::remove_for(id)?;
        Ok(Some(thing))
    }
} else {
    Ok(None)
}
```

## Improvements

### Retry Policies

The examples above do include retry logic that can be helpful in understanding
how, for example, we retry in the presence of the *empty* object.

The following trait describes the behavior of a retry policy, an object that
determines whether to retry or not.

```rust
pub trait RetryPolicy {
    fn record(&mut self);
    fn retry_on(&self, _error: &impl std::error::Error) -> bool {
        true
    }
    fn again(&self) -> bool;
}
```

The corresponding delay policy is used to generate a duration according to some
rules.

```rust
pub trait DelayPolicy {
    fn delay_for(&mut self) -> Duration;
}
```

These are combined in the blocking loop above by the structure in the following
example, this combines a retry and delay policy into a single new retry policy
that incorporates the delay within the `record` method.

```rust
pub struct RetryWithDelayPolicy<R: RetryPolicy, D: DelayPolicy>
where 
    R: RetryPolicy + Display, 
    D: DelayPolicy + Display,
{
    retry: R,
    delay: D,
}
```

### Cache Hints

One of the problems with the cache as implemented above, is that the constant
TTL used to calculate expiration is not aware of the distribution of time
usually taken by the server to create new things.

Given the following distribution for example the simple cache implementation
of resetting expiration by another 2 minutes is reasonable.

| Elapsed Time | Percentage Complete |
| ------------ | ------------------- |
| 2:00         | 80%                 |
| 4:00         | 85%                 |
| 6:00         | 90%                 |
| 8:00         | 95%                 |
| 10:00        | 100%                |

The following distribution however would timeout the cache frequently resulting
in a maximum of 720 calls to the server for that 100% case. In this example
using an exponential TTL might make more sense to reduce server impact at the
expense of missing some of those that finish early in the wider bands.

| Elapsed Time | Percentage Complete |
| ------------ | ------------------- |
| 2:00         | 80%                 |
| 10:00        | 85%                 |
| 1:00:00      | 90%                 |
| 6:00:00      | 95%                 |
| 24:00:00     | 100%                |

The problem is that the server is typically the one who actually understands
these distributions and specifically understands what drives them. Maybe the
process is linear with the number of *other things* that have to be read to
create our new *thing*, and thus the server could see how many others there
are and predict a likely completion time.

The HTTP protocol applies this assumtion in it's Cache Control implementation
so that clients are informed as to the length of time to cache a server's
response using headers sent back with the response. In our case if the server
were to return the equivalent to the following we would know that it is safe
to cache the response for 2 minutes.

```text
Cache-Control: max-age=120
```

However, HTTP also has more sophisticated cache management possible using
*validators* and *entity tags*.
