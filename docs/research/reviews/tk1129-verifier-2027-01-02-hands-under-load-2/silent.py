import sys
p=sys.argv[1]; s=open(p,encoding='utf8').read()
a='''            Want::Rest {
                post, path, key, ..
            } if w.rest_ok && w.exchange && path.as_bytes() != b"/fapi/v1/time" => {'''
assert s.count(a)==1
s=s.replace(a,a.replace("post, path, key, ..","post, path, key, at_ms, queued"))
b='''                Got::Rest {
                    key,
                    post,
                    status,
                    code,
                }
            }
'''
assert s.count(b)==1
# what the live hands make of no reply, and of a 429: the request comes back as failed
s=s.replace(b,'''                if matches!(status, 0 | 429) && code != i64::MIN && text.starts_with("/fapi/v1/order?") {
                    let away = if status == 429 { 5_000 } else { 0 };
                    Got::Failed(Want::Rest { post, path, key, at_ms, queued }, away)
                } else {
                    Got::Rest { key, post, status, code }
                }
            }
''')
open(p,'w',encoding='utf8').write(s)
