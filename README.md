# brmc

BRMC[^1] is a command-line email client that uses [SMTP][2] for sending emails, [IMAP][3] for recieiving emails, and natively uses [MIME][4] for structuring emails.

## Why

The primary goal behind BRMC is to be, as the name suggests, an email client that fits my own personal use case. Namely, I want a simple command-line based mail client that can interface with Gmail. I normally would have used (neo)mutt for this purpose but I found it's MIME support to not really fit my use case. Specifically, I want to write emails in plain text and have them converted into HTML. (Neo)mutt can do that, but it struggles (in my experience) when it comes to replying to multipart/alternative messages. What I want is to recieve an email with a plain text and html stream and have the quoted reply be the original text stream of that email as well as the original html stream. I decided to write my own email client so that I can achieve this outcome. 

## Who Should Use This?

Primarily me.

This mail client will almost certainly not be as feature-complete as other mail clients and will also not be as well-maintained or bug-free. Once I get to a stage where I am happy with it, development will probably stop. If you want to use it, be my guest. But understand that it is not a great email client for most people.

[^1]: Ben Raz Mail Client

[2]: <https://www.rfc-editor.org/rfc/rfc5321> "SMTP RFC"
[3]: https://www.rfc-editor.org/rfc/rfc9051 "IMAP RFC"
[4]: https://en.wikipedia.org/wiki/MIME "Wikipedia page for MIME (it is a series of RFCs, not a specific RFC)"
