#!/usr/bin/env python3
"""Generate Phase 3 and 4A standard library modules.

REST modules share one checked HTTP runtime so native programs and Workers
send the same requests. IMAP and SMTP stay native.
"""
from __future__ import annotations

import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
STDLIB = ROOT / "src" / "stdlib"
DOCS = ROOT / "docs" / "language"

# kind: rest | email | imap | smtp
# auth: bearer | basic
MODULES = [
    dict(name="gmail", title="Gmail", kind="email", worker=True,
         base="https://gmail.googleapis.com", token="GMAIL_ACCESS_TOKEN",
         url_env="GMAIL_API_URL", auth="bearer",
         blurb="Read the café inbox, save a draft and send a reply from Gmail."),
    dict(name="gdocs", title="Google Docs", kind="rest", worker=True,
         base="https://docs.googleapis.com", token="GOOGLE_DOCS_ACCESS_TOKEN",
         url_env="GOOGLE_DOCS_API_URL", auth="bearer",
         blurb="Create a menu document and read its text back."),
    dict(name="gsheets", title="Google Sheets", kind="rest", worker=True,
         base="https://sheets.googleapis.com", token="GOOGLE_SHEETS_ACCESS_TOKEN",
         url_env="GOOGLE_SHEETS_API_URL", auth="bearer",
         blurb="Read and write the prices on a café spreadsheet."),
    dict(name="gslides", title="Google Slides", kind="rest", worker=True,
         base="https://slides.googleapis.com", token="GOOGLE_SLIDES_ACCESS_TOKEN",
         url_env="GOOGLE_SLIDES_API_URL", auth="bearer",
         blurb="Create a short slide deck for the daily specials."),
    dict(name="gcalendar", title="Google Calendar", kind="rest", worker=True,
         base="https://www.googleapis.com", token="GOOGLE_CALENDAR_ACCESS_TOKEN",
         url_env="GOOGLE_CALENDAR_API_URL", auth="bearer",
         blurb="List today's bookings and add a new one."),
    dict(name="gcontacts", title="Google Contacts", kind="rest", worker=True,
         base="https://people.googleapis.com", token="GOOGLE_CONTACTS_ACCESS_TOKEN",
         url_env="GOOGLE_CONTACTS_API_URL", auth="bearer",
         blurb="Find a customer and save a new contact."),
    dict(name="outlook", title="Outlook", kind="email", worker=True,
         base="https://graph.microsoft.com", token="OUTLOOK_ACCESS_TOKEN",
         url_env="OUTLOOK_API_URL", auth="bearer",
         blurb="Read the café inbox, save a draft and send a reply from Outlook."),
    dict(name="onedrive", title="OneDrive", kind="rest", worker=True,
         base="https://graph.microsoft.com", token="ONEDRIVE_ACCESS_TOKEN",
         url_env="ONEDRIVE_API_URL", auth="bearer",
         blurb="Save a menu file in OneDrive and read it back."),
    dict(name="teams", title="Microsoft Teams", kind="rest", worker=True,
         base="https://graph.microsoft.com", token="TEAMS_ACCESS_TOKEN",
         url_env="TEAMS_API_URL", auth="bearer",
         blurb="List teams and send a short message to a channel."),
    dict(name="mscalendar", title="Microsoft Calendar", kind="rest", worker=True,
         base="https://graph.microsoft.com", token="MSCALENDAR_ACCESS_TOKEN",
         url_env="MSCALENDAR_API_URL", auth="bearer",
         blurb="List Outlook calendar events and add a booking."),
    dict(name="imap", title="IMAP", kind="imap", worker=False,
         base="", token="IMAP_PASSWORD", url_env="IMAP_URL", auth="basic",
         blurb="Read a mailbox on an IMAP server, save a draft and move messages."),
    dict(name="smtp", title="SMTP", kind="smtp", worker=False,
         base="", token="SMTP_PASSWORD", url_env="SMTP_URL", auth="basic",
         blurb="Send a message, a reply or a forward through an SMTP server."),
    dict(name="fastmail", title="Fastmail", kind="email", worker=True,
         base="https://api.fastmail.com", token="FASTMAIL_ACCESS_TOKEN",
         url_env="FASTMAIL_API_URL", auth="bearer",
         blurb="Read the café inbox, save a draft and send a reply from Fastmail."),
    dict(name="shopify", title="Shopify", kind="rest", worker=True,
         base="", token="SHOPIFY_ACCESS_TOKEN", url_env="SHOPIFY_STORE_URL",
         auth="bearer",
         blurb="List products and read an order from a Shopify shop."),
    dict(name="woocommerce", title="WooCommerce", kind="rest", worker=True,
         base="", token="WOOCOMMERCE_KEY", url_env="WOOCOMMERCE_URL",
         auth="basic",
         blurb="List products and read an order from a WooCommerce shop."),
    dict(name="square", title="Square", kind="rest", worker=True,
         base="https://connect.squareup.com", token="SQUARE_ACCESS_TOKEN",
         url_env="SQUARE_API_URL", auth="bearer",
         blurb="List payments and customers from a Square account."),
    dict(name="paypal", title="PayPal", kind="rest", worker=True,
         base="https://api-m.paypal.com", token="PAYPAL_ACCESS_TOKEN",
         url_env="PAYPAL_API_URL", auth="bearer",
         blurb="Create an order and read its status."),
    dict(name="amazon", title="Amazon Selling Partner", kind="rest", worker=True,
         base="https://sellingpartnerapi-na.amazon.com", token="AMAZON_ACCESS_TOKEN",
         url_env="AMAZON_API_URL", auth="bearer",
         blurb="List marketplace orders and catalog items."),
    dict(name="x", title="X", kind="rest", worker=True,
         base="https://api.x.com", token="X_ACCESS_TOKEN", url_env="X_API_URL",
         auth="bearer",
         blurb="Search posts and publish a short update."),
    dict(name="meta", title="Meta", kind="rest", worker=True,
         base="https://graph.facebook.com", token="META_ACCESS_TOKEN",
         url_env="META_API_URL", auth="bearer",
         blurb="Read a Page feed and publish a post."),
    dict(name="linkedin", title="LinkedIn", kind="rest", worker=True,
         base="https://api.linkedin.com", token="LINKEDIN_ACCESS_TOKEN",
         url_env="LINKEDIN_API_URL", auth="bearer",
         blurb="Read a profile and publish a short post."),
    dict(name="youtube", title="YouTube", kind="rest", worker=True,
         base="https://www.googleapis.com", token="YOUTUBE_ACCESS_TOKEN",
         url_env="YOUTUBE_API_URL", auth="bearer",
         blurb="Search videos and read a channel's uploads."),
    dict(name="tiktok", title="TikTok", kind="rest", worker=True,
         base="https://open.tiktokapis.com", token="TIKTOK_ACCESS_TOKEN",
         url_env="TIKTOK_API_URL", auth="bearer",
         blurb="List a creator's videos."),
    dict(name="reddit", title="Reddit", kind="rest", worker=True,
         base="https://oauth.reddit.com", token="REDDIT_ACCESS_TOKEN",
         url_env="REDDIT_API_URL", auth="bearer",
         blurb="Read a subreddit and submit a post."),
    dict(name="airtable", title="Airtable", kind="rest", worker=True,
         base="https://api.airtable.com", token="AIRTABLE_ACCESS_TOKEN",
         url_env="AIRTABLE_API_URL", auth="bearer",
         blurb="List and update rows in a café base."),
    dict(name="asana", title="Asana", kind="rest", worker=True,
         base="https://app.asana.com", token="ASANA_ACCESS_TOKEN",
         url_env="ASANA_API_URL", auth="bearer",
         blurb="List tasks and mark one done."),
    dict(name="jira", title="Jira", kind="rest", worker=True,
         base="", token="JIRA_ACCESS_TOKEN", url_env="JIRA_URL", auth="basic",
         blurb="Search issues and add a comment."),
    dict(name="clickup", title="ClickUp", kind="rest", worker=True,
         base="https://api.clickup.com", token="CLICKUP_ACCESS_TOKEN",
         url_env="CLICKUP_API_URL", auth="bearer",
         blurb="List tasks and create a new one."),
    dict(name="trello", title="Trello", kind="rest", worker=True,
         base="https://api.trello.com", token="TRELLO_ACCESS_TOKEN",
         url_env="TRELLO_API_URL", auth="bearer",
         blurb="List boards and add a card."),
    dict(name="calendly", title="Calendly", kind="rest", worker=True,
         base="https://api.calendly.com", token="CALENDLY_ACCESS_TOKEN",
         url_env="CALENDLY_API_URL", auth="bearer",
         blurb="List scheduled events and the people who booked them."),
    dict(name="docusign", title="DocuSign", kind="rest", worker=True,
         base="https://demo.docusign.net", token="DOCUSIGN_ACCESS_TOKEN",
         url_env="DOCUSIGN_API_URL", auth="bearer",
         blurb="Create an envelope and check whether it is signed."),
]


def pascal(name: str) -> str:
    return "".join(part.capitalize() for part in name.replace("-", "_").split("_")) or name.capitalize()


def prefix(name: str) -> str:
    return "BLASTO_" + name.upper()


def rust_fn(name: str) -> str:
    return "blasto_" + name


# Each operation: (blasto_name, rust_suffix, inputs, method, path_expr, body_expr)
# path_expr and body_expr are Rust snippets using the input names.

def rest_ops(mod: dict) -> list[tuple]:
    n = mod["name"]
    if n == "gdocs":
        return [
            ("getDocument", "get_document", [("id", "text")], "GET",
             'format!("/v1/documents/{}", blasto_gdocs_id(&id)?)', 'String::new()'),
            ("createDocument", "create_document", [("json", "json")], "POST",
             '"/v1/documents".into()', "json"),
            ("updateDocument", "update_document", [("id", "text"), ("json", "json")], "POST",
             'format!("/v1/documents/{}:batchUpdate", blasto_gdocs_id(&id)?)', "json"),
        ]
    if n == "gsheets":
        return [
            ("getSpreadsheet", "get_spreadsheet", [("id", "text")], "GET",
             'format!("/v4/spreadsheets/{}", blasto_gsheets_id(&id)?)', 'String::new()'),
            ("getValues", "get_values", [("id", "text"), ("range", "text")], "GET",
             'format!("/v4/spreadsheets/{}/values/{}", blasto_gsheets_id(&id)?, blasto_gsheets_encode(&range))',
             'String::new()'),
            ("updateValues", "update_values", [("id", "text"), ("range", "text"), ("json", "json")], "PUT",
             'format!("/v4/spreadsheets/{}/values/{}?valueInputOption=RAW", blasto_gsheets_id(&id)?, blasto_gsheets_encode(&range))',
             "json"),
            ("createSpreadsheet", "create_spreadsheet", [("json", "json")], "POST",
             '"/v4/spreadsheets".into()', "json"),
        ]
    if n == "gslides":
        return [
            ("getPresentation", "get_presentation", [("id", "text")], "GET",
             'format!("/v1/presentations/{}", blasto_gslides_id(&id)?)', 'String::new()'),
            ("createPresentation", "create_presentation", [("json", "json")], "POST",
             '"/v1/presentations".into()', "json"),
            ("updatePresentation", "update_presentation", [("id", "text"), ("json", "json")], "POST",
             'format!("/v1/presentations/{}:batchUpdate", blasto_gslides_id(&id)?)', "json"),
        ]
    if n == "gcalendar":
        return [
            ("listEvents", "list_events", [("query", "query")], "GET",
             'format!("/calendar/v3/calendars/primary/events?q={}", blasto_gcalendar_encode(&query))',
             'String::new()'),
            ("getEvent", "get_event", [("id", "text")], "GET",
             'format!("/calendar/v3/calendars/primary/events/{}", blasto_gcalendar_id(&id)?)',
             'String::new()'),
            ("createEvent", "create_event", [("json", "json")], "POST",
             '"/calendar/v3/calendars/primary/events".into()', "json"),
            ("updateEvent", "update_event", [("id", "text"), ("json", "json")], "PUT",
             'format!("/calendar/v3/calendars/primary/events/{}", blasto_gcalendar_id(&id)?)', "json"),
            ("deleteEvent", "delete_event", [("id", "text")], "DELETE",
             'format!("/calendar/v3/calendars/primary/events/{}", blasto_gcalendar_id(&id)?)',
             'String::new()'),
        ]
    if n == "gcontacts":
        return [
            ("listContacts", "list_contacts", [("query", "query")], "GET",
             'format!("/v1/people/me/connections?personFields=names,emailAddresses&pageSize=100&q={}", blasto_gcontacts_encode(&query))',
             'String::new()'),
            ("getContact", "get_contact", [("id", "text")], "GET",
             'format!("/v1/{}?personFields=names,emailAddresses", blasto_gcontacts_id(&id)?)',
             'String::new()'),
            ("createContact", "create_contact", [("json", "json")], "POST",
             '"/v1/people:createContact".into()', "json"),
            ("updateContact", "update_contact", [("id", "text"), ("json", "json")], "PATCH",
             'format!("/v1/{}:updateContact?updatePersonFields=names,emailAddresses", blasto_gcontacts_id(&id)?)',
             "json"),
            ("deleteContact", "delete_contact", [("id", "text")], "DELETE",
             'format!("/v1/{}:deleteContact", blasto_gcontacts_id(&id)?)', 'String::new()'),
        ]
    if n == "onedrive":
        return [
            ("listFiles", "list_files", [("query", "query")], "GET",
             'if query.trim().is_empty() { "/v1.0/me/drive/root/children".into() } else { format!("/v1.0/me/drive/root/search(q=\'{}\')", blasto_onedrive_encode(&query)) }',
             'String::new()'),
            ("download", "download", [("id", "text")], "GET",
             'format!("/v1.0/me/drive/items/{}/content", blasto_onedrive_id(&id)?)', 'String::new()'),
            ("upload", "upload", [("name", "text"), ("body", "text")], "PUT",
             'format!("/v1.0/me/drive/root:/{}:/content", blasto_onedrive_encode(&name))', "body"),
            ("deleteFile", "delete_file", [("id", "text")], "DELETE",
             'format!("/v1.0/me/drive/items/{}", blasto_onedrive_id(&id)?)', 'String::new()'),
        ]
    if n == "teams":
        return [
            ("listTeams", "list_teams", [], "GET", '"/v1.0/me/joinedTeams".into()', 'String::new()'),
            ("listChannels", "list_channels", [("teamId", "text")], "GET",
             'format!("/v1.0/teams/{}/channels", blasto_teams_id(&teamId)?)', 'String::new()'),
            ("listMessages", "list_messages", [("teamId", "text"), ("channelId", "text")], "GET",
             'format!("/v1.0/teams/{}/channels/{}/messages", blasto_teams_id(&teamId)?, blasto_teams_id(&channelId)?)',
             'String::new()'),
            ("sendMessage", "send_message", [("teamId", "text"), ("channelId", "text"), ("json", "json")], "POST",
             'format!("/v1.0/teams/{}/channels/{}/messages", blasto_teams_id(&teamId)?, blasto_teams_id(&channelId)?)',
             "json"),
        ]
    if n == "mscalendar":
        return [
            ("listEvents", "list_events", [("query", "query")], "GET",
             'format!("/v1.0/me/events?$search={}", blasto_mscalendar_encode(&query))', 'String::new()'),
            ("getEvent", "get_event", [("id", "text")], "GET",
             'format!("/v1.0/me/events/{}", blasto_mscalendar_id(&id)?)', 'String::new()'),
            ("createEvent", "create_event", [("json", "json")], "POST",
             '"/v1.0/me/events".into()', "json"),
            ("updateEvent", "update_event", [("id", "text"), ("json", "json")], "PATCH",
             'format!("/v1.0/me/events/{}", blasto_mscalendar_id(&id)?)', "json"),
            ("deleteEvent", "delete_event", [("id", "text")], "DELETE",
             'format!("/v1.0/me/events/{}", blasto_mscalendar_id(&id)?)', 'String::new()'),
        ]
    if n == "shopify":
        return [
            ("listProducts", "list_products", [("query", "query")], "GET",
             'format!("/admin/api/2024-10/products.json?title={}", blasto_shopify_encode(&query))',
             'String::new()'),
            ("getProduct", "get_product", [("id", "text")], "GET",
             'format!("/admin/api/2024-10/products/{}.json", blasto_shopify_id(&id)?)', 'String::new()'),
            ("createProduct", "create_product", [("json", "json")], "POST",
             '"/admin/api/2024-10/products.json".into()', "json"),
            ("updateProduct", "update_product", [("id", "text"), ("json", "json")], "PUT",
             'format!("/admin/api/2024-10/products/{}.json", blasto_shopify_id(&id)?)', "json"),
            ("deleteProduct", "delete_product", [("id", "text")], "DELETE",
             'format!("/admin/api/2024-10/products/{}.json", blasto_shopify_id(&id)?)', 'String::new()'),
            ("listOrders", "list_orders", [("query", "query")], "GET",
             'format!("/admin/api/2024-10/orders.json?status=any&name={}", blasto_shopify_encode(&query))',
             'String::new()'),
            ("getOrder", "get_order", [("id", "text")], "GET",
             'format!("/admin/api/2024-10/orders/{}.json", blasto_shopify_id(&id)?)', 'String::new()'),
        ]
    if n == "woocommerce":
        return [
            ("listProducts", "list_products", [("query", "query")], "GET",
             'format!("/wp-json/wc/v3/products?search={}", blasto_woocommerce_encode(&query))',
             'String::new()'),
            ("getProduct", "get_product", [("id", "text")], "GET",
             'format!("/wp-json/wc/v3/products/{}", blasto_woocommerce_id(&id)?)', 'String::new()'),
            ("createProduct", "create_product", [("json", "json")], "POST",
             '"/wp-json/wc/v3/products".into()', "json"),
            ("updateProduct", "update_product", [("id", "text"), ("json", "json")], "PUT",
             'format!("/wp-json/wc/v3/products/{}", blasto_woocommerce_id(&id)?)', "json"),
            ("deleteProduct", "delete_product", [("id", "text")], "DELETE",
             'format!("/wp-json/wc/v3/products/{}?force=true", blasto_woocommerce_id(&id)?)',
             'String::new()'),
            ("listOrders", "list_orders", [("query", "query")], "GET",
             'format!("/wp-json/wc/v3/orders?search={}", blasto_woocommerce_encode(&query))',
             'String::new()'),
            ("getOrder", "get_order", [("id", "text")], "GET",
             'format!("/wp-json/wc/v3/orders/{}", blasto_woocommerce_id(&id)?)', 'String::new()'),
        ]
    if n == "square":
        return [
            ("listPayments", "list_payments", [("query", "query")], "GET",
             'format!("/v2/payments?{}", blasto_square_encode(&query))', 'String::new()'),
            ("getPayment", "get_payment", [("id", "text")], "GET",
             'format!("/v2/payments/{}", blasto_square_id(&id)?)', 'String::new()'),
            ("listCustomers", "list_customers", [("query", "query")], "GET",
             'format!("/v2/customers?{}", blasto_square_encode(&query))', 'String::new()'),
            ("createCustomer", "create_customer", [("json", "json")], "POST",
             '"/v2/customers".into()', "json"),
            ("listCatalog", "list_catalog", [("query", "query")], "GET",
             'format!("/v2/catalog/list?{}", blasto_square_encode(&query))', 'String::new()'),
        ]
    if n == "paypal":
        return [
            ("createOrder", "create_order", [("json", "json")], "POST",
             '"/v2/checkout/orders".into()', "json"),
            ("getOrder", "get_order", [("id", "text")], "GET",
             'format!("/v2/checkout/orders/{}", blasto_paypal_id(&id)?)', 'String::new()'),
            ("captureOrder", "capture_order", [("id", "text")], "POST",
             'format!("/v2/checkout/orders/{}/capture", blasto_paypal_id(&id)?)',
             '"{}".into()'),
            ("listOrders", "list_orders", [("query", "query")], "GET",
             'format!("/v2/checkout/orders?{}", blasto_paypal_encode(&query))', 'String::new()'),
        ]
    if n == "amazon":
        return [
            ("listOrders", "list_orders", [("query", "query")], "GET",
             'format!("/orders/v0/orders?{}", blasto_amazon_encode(&query))', 'String::new()'),
            ("getOrder", "get_order", [("id", "text")], "GET",
             'format!("/orders/v0/orders/{}", blasto_amazon_id(&id)?)', 'String::new()'),
            ("listCatalog", "list_catalog", [("query", "query")], "GET",
             'format!("/catalog/2022-04-01/items?keywords={}", blasto_amazon_encode(&query))',
             'String::new()'),
            ("getCatalogItem", "get_catalog_item", [("id", "text")], "GET",
             'format!("/catalog/2022-04-01/items/{}", blasto_amazon_id(&id)?)', 'String::new()'),
        ]
    if n == "x":
        return [
            ("searchPosts", "search_posts", [("query", "query")], "GET",
             'format!("/2/tweets/search/recent?query={}", blasto_x_encode(&query))', 'String::new()'),
            ("getPost", "get_post", [("id", "text")], "GET",
             'format!("/2/tweets/{}", blasto_x_id(&id)?)', 'String::new()'),
            ("createPost", "create_post", [("json", "json")], "POST", '"/2/tweets".into()', "json"),
            ("deletePost", "delete_post", [("id", "text")], "DELETE",
             'format!("/2/tweets/{}", blasto_x_id(&id)?)', 'String::new()'),
            ("getUser", "get_user", [("id", "text")], "GET",
             'format!("/2/users/{}", blasto_x_id(&id)?)', 'String::new()'),
        ]
    if n == "meta":
        return [
            ("listPosts", "list_posts", [("id", "text")], "GET",
             'format!("/v21.0/{}/feed", blasto_meta_id(&id)?)', 'String::new()'),
            ("getPost", "get_post", [("id", "text")], "GET",
             'format!("/v21.0/{}", blasto_meta_id(&id)?)', 'String::new()'),
            ("createPost", "create_post", [("id", "text"), ("json", "json")], "POST",
             'format!("/v21.0/{}/feed", blasto_meta_id(&id)?)', "json"),
            ("deletePost", "delete_post", [("id", "text")], "DELETE",
             'format!("/v21.0/{}", blasto_meta_id(&id)?)', 'String::new()'),
        ]
    if n == "linkedin":
        return [
            ("getProfile", "get_profile", [], "GET", '"/v2/userinfo".into()', 'String::new()'),
            ("createPost", "create_post", [("json", "json")], "POST", '"/v2/ugcPosts".into()', "json"),
            ("getPost", "get_post", [("id", "text")], "GET",
             'format!("/v2/ugcPosts/{}", blasto_linkedin_id(&id)?)', 'String::new()'),
            ("deletePost", "delete_post", [("id", "text")], "DELETE",
             'format!("/v2/ugcPosts/{}", blasto_linkedin_id(&id)?)', 'String::new()'),
        ]
    if n == "youtube":
        return [
            ("search", "search", [("query", "query")], "GET",
             'format!("/youtube/v3/search?part=snippet&q={}", blasto_youtube_encode(&query))',
             'String::new()'),
            ("getVideo", "get_video", [("id", "text")], "GET",
             'format!("/youtube/v3/videos?part=snippet,contentDetails&id={}", blasto_youtube_id(&id)?)',
             'String::new()'),
            ("listPlaylists", "list_playlists", [("query", "query")], "GET",
             'format!("/youtube/v3/playlists?part=snippet&mine=true&q={}", blasto_youtube_encode(&query))',
             'String::new()'),
        ]
    if n == "tiktok":
        return [
            ("listVideos", "list_videos", [("query", "query")], "POST",
             '"/v2/video/list/".into()',
             'if query.trim().is_empty() { r#"{"max_count":20}"#.into() } else { query }'),
            ("getVideo", "get_video", [("id", "text")], "POST",
             '"/v2/video/query/".into()',
             'format!(r#"{{"filters":{{"video_ids":["{}"]}}}}"#, blasto_tiktok_id(&id)?)'),
        ]
    if n == "reddit":
        return [
            ("listPosts", "list_posts", [("query", "query")], "GET",
             'format!("/r/{}/hot", if query.trim().is_empty() { "all".into() } else { blasto_reddit_id(&query)? })',
             'String::new()'),
            ("getPost", "get_post", [("id", "text")], "GET",
             'format!("/comments/{}", blasto_reddit_id(&id)?)', 'String::new()'),
            ("submitPost", "submit_post", [("json", "json")], "POST", '"/api/submit".into()', "json"),
            ("comment", "comment", [("json", "json")], "POST", '"/api/comment".into()', "json"),
        ]
    if n == "airtable":
        return [
            ("listRecords", "list_records", [("base", "text"), ("table", "text")], "GET",
             'format!("/v0/{}/{}", blasto_airtable_id(&base)?, blasto_airtable_encode(&table))',
             'String::new()'),
            ("getRecord", "get_record", [("base", "text"), ("table", "text"), ("id", "text")], "GET",
             'format!("/v0/{}/{}/{}", blasto_airtable_id(&base)?, blasto_airtable_encode(&table), blasto_airtable_id(&id)?)',
             'String::new()'),
            ("createRecord", "create_record", [("base", "text"), ("table", "text"), ("json", "json")], "POST",
             'format!("/v0/{}/{}", blasto_airtable_id(&base)?, blasto_airtable_encode(&table))', "json"),
            ("updateRecord", "update_record",
             [("base", "text"), ("table", "text"), ("id", "text"), ("json", "json")], "PATCH",
             'format!("/v0/{}/{}/{}", blasto_airtable_id(&base)?, blasto_airtable_encode(&table), blasto_airtable_id(&id)?)',
             "json"),
            ("deleteRecord", "delete_record", [("base", "text"), ("table", "text"), ("id", "text")], "DELETE",
             'format!("/v0/{}/{}/{}", blasto_airtable_id(&base)?, blasto_airtable_encode(&table), blasto_airtable_id(&id)?)',
             'String::new()'),
        ]
    if n == "asana":
        return [
            ("listTasks", "list_tasks", [("query", "query")], "GET",
             'format!("/api/1.0/tasks?{}", blasto_asana_encode(&query))', 'String::new()'),
            ("getTask", "get_task", [("id", "text")], "GET",
             'format!("/api/1.0/tasks/{}", blasto_asana_id(&id)?)', 'String::new()'),
            ("createTask", "create_task", [("json", "json")], "POST", '"/api/1.0/tasks".into()', "json"),
            ("updateTask", "update_task", [("id", "text"), ("json", "json")], "PUT",
             'format!("/api/1.0/tasks/{}", blasto_asana_id(&id)?)', "json"),
            ("deleteTask", "delete_task", [("id", "text")], "DELETE",
             'format!("/api/1.0/tasks/{}", blasto_asana_id(&id)?)', 'String::new()'),
        ]
    if n == "jira":
        return [
            ("searchIssues", "search_issues", [("query", "query")], "GET",
             'format!("/rest/api/3/search?jql={}", blasto_jira_encode(&query))', 'String::new()'),
            ("getIssue", "get_issue", [("id", "text")], "GET",
             'format!("/rest/api/3/issue/{}", blasto_jira_id(&id)?)', 'String::new()'),
            ("createIssue", "create_issue", [("json", "json")], "POST",
             '"/rest/api/3/issue".into()', "json"),
            ("updateIssue", "update_issue", [("id", "text"), ("json", "json")], "PUT",
             'format!("/rest/api/3/issue/{}", blasto_jira_id(&id)?)', "json"),
            ("commentIssue", "comment_issue", [("id", "text"), ("json", "json")], "POST",
             'format!("/rest/api/3/issue/{}/comment", blasto_jira_id(&id)?)', "json"),
            ("deleteIssue", "delete_issue", [("id", "text")], "DELETE",
             'format!("/rest/api/3/issue/{}", blasto_jira_id(&id)?)', 'String::new()'),
        ]
    if n == "clickup":
        return [
            ("listTasks", "list_tasks", [("id", "text")], "GET",
             'format!("/api/v2/list/{}/task", blasto_clickup_id(&id)?)', 'String::new()'),
            ("getTask", "get_task", [("id", "text")], "GET",
             'format!("/api/v2/task/{}", blasto_clickup_id(&id)?)', 'String::new()'),
            ("createTask", "create_task", [("id", "text"), ("json", "json")], "POST",
             'format!("/api/v2/list/{}/task", blasto_clickup_id(&id)?)', "json"),
            ("updateTask", "update_task", [("id", "text"), ("json", "json")], "PUT",
             'format!("/api/v2/task/{}", blasto_clickup_id(&id)?)', "json"),
            ("deleteTask", "delete_task", [("id", "text")], "DELETE",
             'format!("/api/v2/task/{}", blasto_clickup_id(&id)?)', 'String::new()'),
        ]
    if n == "trello":
        return [
            ("listBoards", "list_boards", [], "GET", '"/1/members/me/boards".into()', 'String::new()'),
            ("listCards", "list_cards", [("id", "text")], "GET",
             'format!("/1/boards/{}/cards", blasto_trello_id(&id)?)', 'String::new()'),
            ("getCard", "get_card", [("id", "text")], "GET",
             'format!("/1/cards/{}", blasto_trello_id(&id)?)', 'String::new()'),
            ("createCard", "create_card", [("json", "json")], "POST", '"/1/cards".into()', "json"),
            ("updateCard", "update_card", [("id", "text"), ("json", "json")], "PUT",
             'format!("/1/cards/{}", blasto_trello_id(&id)?)', "json"),
            ("deleteCard", "delete_card", [("id", "text")], "DELETE",
             'format!("/1/cards/{}", blasto_trello_id(&id)?)', 'String::new()'),
        ]
    if n == "calendly":
        return [
            ("getUser", "get_user", [], "GET", '"/users/me".into()', 'String::new()'),
            ("listEvents", "list_events", [("query", "query")], "GET",
             'format!("/scheduled_events?{}", blasto_calendly_encode(&query))', 'String::new()'),
            ("getEvent", "get_event", [("id", "text")], "GET",
             'format!("/scheduled_events/{}", blasto_calendly_id(&id)?)', 'String::new()'),
            ("listInvitees", "list_invitees", [("id", "text")], "GET",
             'format!("/scheduled_events/{}/invitees", blasto_calendly_id(&id)?)', 'String::new()'),
            ("cancelEvent", "cancel_event", [("id", "text"), ("json", "json")], "POST",
             'format!("/scheduled_events/{}/cancellation", blasto_calendly_id(&id)?)', "json"),
        ]
    if n == "docusign":
        return [
            ("listEnvelopes", "list_envelopes", [("query", "query")], "GET",
             'format!("/restapi/v2.1/accounts/me/envelopes?{}", blasto_docusign_encode(&query))',
             'String::new()'),
            ("getEnvelope", "get_envelope", [("id", "text")], "GET",
             'format!("/restapi/v2.1/accounts/me/envelopes/{}", blasto_docusign_id(&id)?)',
             'String::new()'),
            ("createEnvelope", "create_envelope", [("json", "json")], "POST",
             '"/restapi/v2.1/accounts/me/envelopes".into()', "json"),
            ("updateEnvelope", "update_envelope", [("id", "text"), ("json", "json")], "PUT",
             'format!("/restapi/v2.1/accounts/me/envelopes/{}", blasto_docusign_id(&id)?)', "json"),
        ]
    raise SystemExit(f"no rest ops for {n}")


EMAIL_OPS = [
    ("listMessages", "list_messages", [("query", "query")]),
    ("listThreads", "list_threads", [("query", "query")]),
    ("getMessage", "get_message", [("id", "text")]),
    ("getAttachment", "get_attachment", [("id", "text"), ("attachmentId", "text")]),
    ("listDrafts", "list_drafts", []),
    ("createDraft", "create_draft", [("json", "json")]),
    ("updateDraft", "update_draft", [("id", "text"), ("json", "json")]),
    ("deleteDraft", "delete_draft", [("id", "text")]),
    ("send", "send", [("json", "json")]),
    ("sendDraft", "send_draft", [("id", "text")]),
    ("listLabels", "list_labels", []),
    ("createLabel", "create_label", [("name", "text")]),
    ("deleteLabel", "delete_label", [("id", "text")]),
    ("addLabel", "add_label", [("id", "text"), ("labelId", "text")]),
    ("removeLabel", "remove_label", [("id", "text"), ("labelId", "text")]),
    ("markRead", "mark_read", [("id", "text")]),
    ("markUnread", "mark_unread", [("id", "text")]),
    ("archive", "archive", [("id", "text")]),
    ("trash", "trash", [("id", "text")]),
    ("deleteMessage", "delete_message", [("id", "text")]),
]


IMAP_OPS = EMAIL_OPS[:]  # same inbox surface
SMTP_OPS = [
    ("send", "send", [("json", "json")]),
    ("reply", "reply", [("json", "json")]),
    ("forward", "forward", [("json", "json")]),
]


def input_decl(kind: str) -> str:
    return {
        "text": 'Input::Text("{name}")',
        "query": 'Input::Text("{name}")',
        "json": 'Input::Text("{name}")',
    }[kind]


def write_module_rs(mod: dict, ops: list) -> str:
    name = mod["name"]
    p = pascal(name)
    lines = [
        f'//! `blasto:{name}`: {mod["blurb"]}',
        (
            "use super::{Function, Input, Module, OptionField, OptionKind, WorkerHost};"
            if mod["worker"]
            else "use super::{Function, Input, Module, OptionField, OptionKind};"
        ),
        "",
        "pub(super) static MODULE: Module = Module {",
        f'    name: "{name}",',
        "    functions: &[",
    ]
    for op in ops:
        blasto, suffix, inputs = op[0], op[1], op[2]
        if not inputs:
            ins = "&[]"
        elif len(inputs) == 1:
            n, k = inputs[0]
            kind = {"text": "Text", "query": "Text", "json": "Text"}[k]
            ins = f'&[Input::{kind}("{n}")]'
        else:
            parts = []
            for n, k in inputs:
                kind = {"text": "Text", "query": "Text", "json": "Text"}[k]
                parts.append(f'Input::{kind}("{n}")')
            ins = "&[" + ", ".join(parts) + "]"
        lines += [
            "        Function {",
            f'            name: "{blasto}",',
            f'            rust: "blasto_{name}_{suffix}",',
            f"            inputs: {ins},",
            "        },",
        ]
    options = [
        '        OptionField {',
        '            name: "tokenEnv",',
        '            rust: "token_env",',
        "            kind: OptionKind::Env,",
        "        },",
        "        OptionField {",
        '            name: "urlEnv",',
        '            rust: "url_env",',
        "            kind: OptionKind::Env,",
        "        },",
    ]
    if mod["kind"] in ("imap", "smtp"):
        options += [
            "        OptionField {",
            '            name: "userEnv",',
            '            rust: "user_env",',
            "            kind: OptionKind::Env,",
            "        },",
        ]
    lines += [
        "    ],",
        "    options: &[",
        *options,
        "    ],",
        f'    options_type: "Blasto{p}Options",',
        "    renamed: &[],",
    ]
    if mod["kind"] in ("email", "imap"):
        lines[-1] = '    renamed: &[("list", "listMessages"), ("read", "getMessage")],'
    lines += [
        f'    runtime: include_str!("{name}.rs.template"),',
        f'    offline: include_str!("{name}_offline.rs.template"),',
        f'    native: include_str!("{name}_native.rs.template"),',
        f'    crates: include_str!("{name}.crates.template"),',
    ]
    if mod["worker"]:
        lines += [
            "    worker: Some(WorkerHost {",
            f'        rust: include_str!("{name}_worker.rs.template"),',
            f'        javascript: include_str!("{name}_worker.mjs.template"),',
            "    }),",
        ]
    else:
        lines.append("    worker: None,")
    lines += [
        "};",
        "",
        "#[cfg(test)]",
        "#[allow(dead_code, non_snake_case)]",
        "mod runtime {",
        *(
            ["    use crate::json::quoted;", ""]
            if mod["worker"]
            else []
        ),
        f'    include!("{name}.rs.template");',
    ]
    if mod["worker"]:
        lines.append(f'    include!("{name}_worker.rs.template");')
        lines += [
            "",
            "    fn blasto_std_host(request: &str) -> Result<String, String> {",
            "        Ok(request.to_owned())",
            "    }",
            "",
            "    fn message(result: Result<String, String>) -> serde_json::Value {",
            "        serde_json::from_str(&result.unwrap()).unwrap()",
            "    }",
        ]
    else:
        lines += [
            "",
            f"    fn blasto_{name}_transport(request: Blasto{p}Request) -> Result<String, String> {{",
            "        Ok(format!(\"{} {}\", request.action, request.body))",
            "    }",
        ]
    # unit tests
    first = ops[0]
    call_args = []
    for n, k in first[2]:
        sample = {"query": '"tea"', "json": '"{\\"to\\":\\"a@b.c\\",\\"subject\\":\\"Hi\\",\\"body\\":\\"Tea\\"}"', "text": '"abc123"'}[k]
        if n in ("name", "range", "table"):
            sample = '"today"'
        if n == "json" and first[0] in ("listVideos",):
            sample = '""'
        call_args.append(f"{sample}.into()")
    call_args.append("Default::default()")
    call = f"blasto_{name}_{first[1]}({', '.join(call_args)})"
    lines += [
        "",
        "    #[test]",
        "    fn a_checked_call_keeps_secrets_out_of_the_request() {",
        f"        let result = {call};",
        "        assert!(result.is_ok(), \"{result:?}\");",
    ]
    if mod["worker"]:
        lines += [
            "        let data = message(result);",
            f'        assert_eq!(data["module"], "{name}");',
            '        assert_eq!(data["token"], "' + mod["token"] + '");',
            '        assert!(data.get("secret").is_none());',
        ]
    lines += [
        "    }",
        "",
        "    #[test]",
        "    fn bad_ids_and_text_are_rejected() {",
    ]
    # find an op with id
    id_op = next((op for op in ops if any(n in ("id", "teamId", "base") for n, _ in op[2])), None)
    if id_op:
        args = []
        for n, k in id_op[2]:
            args.append('"a/b".into()' if n in ("id", "teamId", "channelId", "attachmentId", "labelId", "base") else '"{}".into()' if k == "json" else '"x".into()')
        args.append("Default::default()")
        lines.append(f"        let result = blasto_{name}_{id_op[1]}({', '.join(args)});")
        lines.append('        let reason = result.unwrap_err();')
        lines.append('        assert!(reason.contains("ID") || reason.contains("name") || reason.contains("use "), "{reason}");')
    elif name == "smtp":
        lines += [
            '        let result = blasto_smtp_send("not json".into(), Default::default());',
            "        let reason = result.unwrap_err();",
            '        assert!(reason.contains("JSON") || reason.contains("write "), "{reason}");',
        ]
    else:
        lines.append("        unreachable!();")
    lines += [
        "    }",
        "}",
        "",
    ]
    return "\n".join(lines)


REST_RUNTIME = r'''// Check every request here so native programs and Workers follow one set of
// rules. Reasons are fixed text. They never repeat a token or a password.
const {P}_LIMIT: usize = 1024 * 1024;
const {P}_BASE: &str = "{base}";
const {P}_TOKEN: &str = "{token}";
const {P}_URL: &str = "{url_env}";
const {P}_AUTH: &str = "{auth}";
const {P}_NAME: &str = "{title}";

#[derive(Default)]
struct Blasto{Ty}Options {{
    token_env: Option<&'static str>,
    url_env: Option<&'static str>,
}}

struct Blasto{Ty}Request {{
    action: &'static str,
    method: &'static str,
    path: String,
    body: String,
    token_env: Option<&'static str>,
    url_env: Option<&'static str>,
}}

fn {fn}_id(id: &str) -> Result<String, String> {{
    let allowed = |b: u8| {{
        b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'@' | b':' | b'+')
    }};
    if id.is_empty() || id.len() > 256 || !id.bytes().all(allowed) {{
        return Err("use an ID from the service, not a path or a web address".into());
    }}
    Ok(id.to_owned())
}}

fn {fn}_query(query: &str) -> Result<(), String> {{
    if query.len() > 4096 || query.contains('\0') {{
        return Err("use a search of up to 4096 bytes".into());
    }}
    Ok(())
}}

fn {fn}_json(json: &str) -> Result<(), String> {{
    let trimmed = json.trim();
    if trimmed.len() > {P}_LIMIT || !(trimmed.starts_with('{{') || trimmed.starts_with('[')) {{
        return Err("write a JSON object or list of up to 1 MiB".into());
    }}
    if json.contains('\0') {{
        return Err("write a JSON object or list of up to 1 MiB".into());
    }}
    Ok(())
}}

fn {fn}_text(text: &str) -> Result<(), String> {{
    if text.len() > {P}_LIMIT || text.contains('\0') {{
        return Err("use text of up to 1 MiB".into());
    }}
    Ok(())
}}

fn {fn}_encode(text: &str) -> String {{
    let mut encoded = String::new();
    for byte in text.bytes() {{
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {{
            encoded.push(char::from(byte));
        }} else {{
            encoded.push_str(&format!("%{{byte:02X}}"));
        }}
    }}
    encoded
}}

fn {fn}_valid_token(token: &str) -> bool {{
    !token.is_empty() && token.bytes().all(|b| b.is_ascii_graphic())
}}

fn {fn}_call(
    action: &'static str,
    method: &'static str,
    path: String,
    body: String,
    options: Blasto{Ty}Options,
) -> Result<String, String> {{
    {fn}_transport(Blasto{Ty}Request {{
        action,
        method,
        path,
        body,
        token_env: options.token_env,
        url_env: options.url_env,
    }})
}}

fn {fn}_rejected(status: u16) -> String {{
    match status {{
        401 => format!("{{{P}_NAME}} refused the token. It may have expired"),
        403 => format!("this {{{P}_NAME}} account or token may not do that"),
        404 => format!("{{{P}_NAME}} has nothing with this ID"),
        429 => "too many requests. Try again later".into(),
        _ => format!("{{{P}_NAME}} rejected the request with HTTP {{status}}"),
    }}
}}
'''


def rest_functions(mod: dict, ops: list) -> str:
    name = mod["name"]
    ty = pascal(name)
    fn = rust_fn(name)
    chunks = []
    for blasto, suffix, inputs, method, path, body in ops:
        args = []
        checks = []
        for n, k in inputs:
            args.append(f"{n}: String")
            if k == "query":
                checks.append(f"    {fn}_query(&{n})?;")
            elif k == "json":
                checks.append(f"    {fn}_json(&{n})?;")
            elif n in ("name", "range", "table"):
                checks.append(f"    {fn}_text(&{n})?;")
                checks.append(f"    if {n}.trim().is_empty() {{ return Err(\"use a name of 1 or more bytes\".into()); }}")
        args.append(f"options: Blasto{ty}Options")
        body_expr = body if body != "json" and body != "body" else body
        chunks.append(
            f"fn {fn}_{suffix}({', '.join(args)}) -> Result<String, String> {{\n"
            + ("\n".join(checks) + "\n" if checks else "")
            + f"    {fn}_call(\"{blasto}\", \"{method}\", {path}, {body_expr}, options)\n"
            + "}\n"
        )
    return "\n".join(chunks)


EMAIL_RUNTIME_EXTRA = r'''
fn {fn}_mail(json: &str) -> Result<String, String> {
    {fn}_json(json)?;
    if !json.contains("\"to\"") || !json.contains("\"subject\"") || !json.contains("\"body\"") {
        return Err("write JSON with to, subject and body".into());
    }
    Ok(json.to_owned())
}

fn {fn}_field(json: &str, name: &str) -> String {
    let key = format!("\"{name}\"");
    let Some(at) = json.find(&key) else { return String::new() };
    let rest = json[at + key.len()..].trim_start_matches([':', ' ', '\n', '\r']);
    if let Some(text) = rest.strip_prefix('"') {
        let mut out = String::new();
        let mut chars = text.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            } else if ch == '"' {
                break;
            } else {
                out.push(ch);
            }
        }
        out
    } else {
        String::new()
    }
}

fn {fn}_escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "")
}

fn {fn}_b64url(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(char::from(TABLE[((n >> 18) & 63) as usize]));
        out.push(char::from(TABLE[((n >> 12) & 63) as usize]));
        if chunk.len() > 1 {
            out.push(char::from(TABLE[((n >> 6) & 63) as usize]));
        }
        if chunk.len() > 2 {
            out.push(char::from(TABLE[(n & 63) as usize]));
        }
    }
    out
}

fn {fn}_mime(json: &str) -> Result<String, String> {
    let to = {fn}_field(json, "to");
    let subject = {fn}_field(json, "subject");
    let body = {fn}_field(json, "body");
    let reply = {fn}_field(json, "inReplyTo");
    if to.is_empty() || subject.is_empty() {
        return Err("write JSON with to, subject and body".into());
    }
    let mut mime = format!("To: {to}\r\nSubject: {subject}\r\nMIME-Version: 1.0\r\n");
    if !reply.is_empty() {
        mime.push_str(&format!("In-Reply-To: {reply}\r\nReferences: {reply}\r\n"));
    }
    if json.contains("\"attachments\"") {
        mime.push_str("Content-Type: multipart/mixed; boundary=blasto\r\n\r\n");
        mime.push_str("--blasto\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n");
        mime.push_str(&body);
        mime.push_str("\r\n");
        let filename = {fn}_field(json, "filename");
        let mime_type = {fn}_field(json, "mimeType");
        let content = {fn}_field(json, "contentBase64");
        if !filename.is_empty() && !content.is_empty() {
            let kind = if mime_type.is_empty() { "application/octet-stream".into() } else { mime_type };
            mime.push_str(&format!(
                "--blasto\r\nContent-Type: {kind}; name=\"{filename}\"\r\nContent-Disposition: attachment; filename=\"{filename}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{content}\r\n"
            ));
        }
        mime.push_str("--blasto--\r\n");
    } else {
        mime.push_str("Content-Type: text/plain; charset=utf-8\r\n\r\n");
        mime.push_str(&body);
    }
    Ok(mime)
}

fn {fn}_gmail_raw(json: &str) -> Result<String, String> {
    Ok({fn}_b64url({fn}_mime(json)?.as_bytes()))
}

fn {fn}_gmail_send_body(json: &str) -> Result<String, String> {
    Ok(format!("{{\"raw\":\"{}\"}}", {fn}_gmail_raw(json)?))
}

fn {fn}_gmail_draft_body(json: &str) -> Result<String, String> {
    Ok(format!("{{\"message\":{{\"raw\":\"{}\"}}}}", {fn}_gmail_raw(json)?))
}

fn {fn}_outlook_message(json: &str) -> Result<String, String> {
    let to = {fn}_escape(&{fn}_field(json, "to"));
    let subject = {fn}_escape(&{fn}_field(json, "subject"));
    let body = {fn}_escape(&{fn}_field(json, "body"));
    let reply = {fn}_escape(&{fn}_field(json, "inReplyTo"));
    let mut message = format!(
        "{{\"subject\":\"{subject}\",\"body\":{{\"contentType\":\"Text\",\"content\":\"{body}\"}},\"toRecipients\":[{{\"emailAddress\":{{\"address\":\"{to}\"}}}}]"
    );
    if !reply.is_empty() {
        message.push_str(&format!(",\"internetMessageHeaders\":[{{\"name\":\"In-Reply-To\",\"value\":\"{reply}\"}}]"));
    }
    let filename = {fn}_escape(&{fn}_field(json, "filename"));
    let mime_type = {fn}_escape(&{fn}_field(json, "mimeType"));
    let content = {fn}_field(json, "contentBase64");
    if !filename.is_empty() && !content.is_empty() {
        let kind = if mime_type.is_empty() { "application/octet-stream".into() } else { mime_type };
        message.push_str(&format!(
            ",\"attachments\":[{{\"@odata.type\":\"#microsoft.graph.fileAttachment\",\"name\":\"{filename}\",\"contentType\":\"{kind}\",\"contentBytes\":\"{content}\"}}]"
        ));
    }
    message.push('}');
    Ok(message)
}

fn {fn}_outlook_send_body(json: &str) -> Result<String, String> {
    Ok(format!("{{\"message\":{},\"saveToSentItems\":true}}", {fn}_outlook_message(json)?))
}

fn {fn}_jmap(method: &str, args: String) -> String {
    format!(
        "{{\"using\":[\"urn:ietf:params:jmap:core\",\"urn:ietf:params:jmap:mail\",\"urn:ietf:params:jmap:submission\"],\"methodCalls\":[[\"{method}\",{args},\"c1\"]]}}"
    )
}
'''


def rust_json(fmt: str, *args: str) -> str:
    """Build a Rust format! call or string literal from a JSON format body."""
    if args:
        body = fmt.replace("\\", "\\\\").replace('"', '\\"')
        return 'format!("' + body + '", ' + ", ".join(args) + ")"
    body = fmt.replace("{{", "{").replace("}}", "}").replace("\\", "\\\\").replace('"', '\\"')
    return '"' + body + '".into()'


def email_functions(mod: dict) -> str:
    name = mod["name"]
    ty = pascal(name)
    fn = rust_fn(name)
    # Provider-specific paths. Mock servers accept the same paths.
    if name == "gmail":
        paths = {
            "list_messages": ('GET', 'format!("/gmail/v1/users/me/messages?q={}", {fn}_encode(&query))', 'String::new()', ["query"]),
            "list_threads": ('GET', 'format!("/gmail/v1/users/me/threads?q={}", {fn}_encode(&query))', 'String::new()', ["query"]),
            "get_message": ('GET', 'format!("/gmail/v1/users/me/messages/{}?format=full", {fn}_id(&id)?)', 'String::new()', ["id"]),
            "get_attachment": ('GET', 'format!("/gmail/v1/users/me/messages/{}/attachments/{}", {fn}_id(&id)?, {fn}_id(&attachmentId)?)', 'String::new()', ["id", "attachmentId"]),
            "list_drafts": ('GET', '"/gmail/v1/users/me/drafts".into()', 'String::new()', []),
            "create_draft": ('POST', '"/gmail/v1/users/me/drafts".into()', '{fn}_gmail_draft_body(&{fn}_mail(&json)?)?', ["json"]),
            "update_draft": ('PUT', 'format!("/gmail/v1/users/me/drafts/{}", {fn}_id(&id)?)', '{fn}_gmail_draft_body(&{fn}_mail(&json)?)?', ["id", "json"]),
            "delete_draft": ('DELETE', 'format!("/gmail/v1/users/me/drafts/{}", {fn}_id(&id)?)', 'String::new()', ["id"]),
            "send": ('POST', '"/gmail/v1/users/me/messages/send".into()', '{fn}_gmail_send_body(&{fn}_mail(&json)?)?', ["json"]),
            "send_draft": ('POST', '"/gmail/v1/users/me/drafts/send".into()', 'format!("{{\\"id\\":\\"{}\\"}}", {fn}_id(&id)?)', ["id"]),
            "list_labels": ('GET', '"/gmail/v1/users/me/labels".into()', 'String::new()', []),
            "create_label": ('POST', '"/gmail/v1/users/me/labels".into()', 'format!("{{\\"name\\":\\"{}\\"}}", name.replace(\'"\', ""))', ["name"]),
            "delete_label": ('DELETE', 'format!("/gmail/v1/users/me/labels/{}", {fn}_id(&id)?)', 'String::new()', ["id"]),
            "add_label": ('POST', 'format!("/gmail/v1/users/me/messages/{}/modify", {fn}_id(&id)?)', 'format!("{{\\"addLabelIds\\":[\\"{}\\"]}}", {fn}_id(&labelId)?)', ["id", "labelId"]),
            "remove_label": ('POST', 'format!("/gmail/v1/users/me/messages/{}/modify", {fn}_id(&id)?)', 'format!("{{\\"removeLabelIds\\":[\\"{}\\"]}}", {fn}_id(&labelId)?)', ["id", "labelId"]),
            "mark_read": ('POST', 'format!("/gmail/v1/users/me/messages/{}/modify", {fn}_id(&id)?)', r'"{\"removeLabelIds\":[\"UNREAD\"]}".into()', ["id"]),
            "mark_unread": ('POST', 'format!("/gmail/v1/users/me/messages/{}/modify", {fn}_id(&id)?)', r'"{\"addLabelIds\":[\"UNREAD\"]}".into()', ["id"]),
            "archive": ('POST', 'format!("/gmail/v1/users/me/messages/{}/modify", {fn}_id(&id)?)', r'"{\"removeLabelIds\":[\"INBOX\"]}".into()', ["id"]),
            "trash": ('POST', 'format!("/gmail/v1/users/me/messages/{}/trash", {fn}_id(&id)?)', 'String::new()', ["id"]),
            "delete_message": ('DELETE', 'format!("/gmail/v1/users/me/messages/{}", {fn}_id(&id)?)', 'String::new()', ["id"]),
        }
    elif name == "outlook":
        paths = {
            "list_messages": ('GET', 'format!("/v1.0/me/messages?$search={}", {fn}_encode(&query))', 'String::new()', ["query"]),
            "list_threads": ('GET', 'format!("/v1.0/me/messages?$select=id,conversationId,subject&$search={}", {fn}_encode(&query))', 'String::new()', ["query"]),
            "get_message": ('GET', 'format!("/v1.0/me/messages/{}?$expand=attachments", {fn}_id(&id)?)', 'String::new()', ["id"]),
            "get_attachment": ('GET', 'format!("/v1.0/me/messages/{}/attachments/{}", {fn}_id(&id)?, {fn}_id(&attachmentId)?)', 'String::new()', ["id", "attachmentId"]),
            "list_drafts": ('GET', '"/v1.0/me/mailFolders/drafts/messages".into()', 'String::new()', []),
            "create_draft": ('POST', '"/v1.0/me/messages".into()', '{fn}_outlook_message(&{fn}_mail(&json)?)?', ["json"]),
            "update_draft": ('PATCH', 'format!("/v1.0/me/messages/{}", {fn}_id(&id)?)', '{fn}_outlook_message(&{fn}_mail(&json)?)?', ["id", "json"]),
            "delete_draft": ('DELETE', 'format!("/v1.0/me/messages/{}", {fn}_id(&id)?)', 'String::new()', ["id"]),
            "send": ('POST', '"/v1.0/me/sendMail".into()', '{fn}_outlook_send_body(&{fn}_mail(&json)?)?', ["json"]),
            "send_draft": ('POST', 'format!("/v1.0/me/messages/{}/send", {fn}_id(&id)?)', 'String::new()', ["id"]),
            "list_labels": ('GET', '"/v1.0/me/mailFolders".into()', 'String::new()', []),
            "create_label": ('POST', '"/v1.0/me/mailFolders".into()', 'format!("{{\\"displayName\\":\\"{}\\"}}", name.replace(\'"\', ""))', ["name"]),
            "delete_label": ('DELETE', 'format!("/v1.0/me/mailFolders/{}", {fn}_id(&id)?)', 'String::new()', ["id"]),
            "add_label": ('POST', 'format!("/v1.0/me/messages/{}/move", {fn}_id(&id)?)', 'format!("{{\\"destinationId\\":\\"{}\\"}}", {fn}_id(&labelId)?)', ["id", "labelId"]),
            "remove_label": ('POST', 'format!("/v1.0/me/messages/{}/move", {fn}_id(&id)?)', 'format!("{{\\"destinationId\\":\\"{}\\"}}", {fn}_id(&labelId)?)', ["id", "labelId"]),
            "mark_read": ('PATCH', 'format!("/v1.0/me/messages/{}", {fn}_id(&id)?)', '"{\\"isRead\\":true}".into()', ["id"]),
            "mark_unread": ('PATCH', 'format!("/v1.0/me/messages/{}", {fn}_id(&id)?)', '"{\\"isRead\\":false}".into()', ["id"]),
            "archive": ('POST', 'format!("/v1.0/me/messages/{}/move", {fn}_id(&id)?)', '"{\\"destinationId\\":\\"archive\\"}".into()', ["id"]),
            "trash": ('POST', 'format!("/v1.0/me/messages/{}/move", {fn}_id(&id)?)', '"{\\"destinationId\\":\\"deleteditems\\"}".into()', ["id"]),
            "delete_message": ('DELETE', 'format!("/v1.0/me/messages/{}", {fn}_id(&id)?)', 'String::new()', ["id"]),
        }
    else:
        # Fastmail JMAP uses one POST path. The action names the method.
        paths = {}
        for suffix, method_name in [
            ("list_messages", "Email/query"),
            ("list_threads", "Thread/query"),
            ("get_message", "Email/get"),
            ("get_attachment", "Email/get"),
            ("list_drafts", "Email/query"),
            ("create_draft", "Email/set"),
            ("update_draft", "Email/set"),
            ("delete_draft", "Email/set"),
            ("send", "EmailSubmission/set"),
            ("send_draft", "EmailSubmission/set"),
            ("list_labels", "Mailbox/get"),
            ("create_label", "Mailbox/set"),
            ("delete_label", "Mailbox/set"),
            ("add_label", "Email/set"),
            ("remove_label", "Email/set"),
            ("mark_read", "Email/set"),
            ("mark_unread", "Email/set"),
            ("archive", "Email/set"),
            ("trash", "Email/set"),
            ("delete_message", "Email/set"),
        ]:
            paths[suffix] = ("POST", '"/jmap/".into()',
                             f'format!("{{{{\\"action\\":\\"{suffix}\\",\\"method\\":\\"{method_name}\\",\\"id\\":\\"{{}}\\",\\"extra\\":\\"{{}}\\",\\"body\\":{{}}}}}}", id_or_empty, extra, body_json)',
                             None)
        # We'll special-case Fastmail below.
    chunks = [EMAIL_RUNTIME_EXTRA.replace("{fn}", fn)]
    op_inputs = {suffix: inputs for _, suffix, inputs in EMAIL_OPS}
    if name != "fastmail":
        for blasto, suffix, inputs in EMAIL_OPS:
            method, path, body, _ = paths[suffix]
            path = path.replace("{fn}", fn)
            body = body.replace("{fn}", fn)
            args = [f"{n}: String" for n, _ in inputs] + [f"options: Blasto{ty}Options"]
            checks = []
            for n, k in inputs:
                if k == "query":
                    checks.append(f"    {fn}_query(&{n})?;")
                elif k == "json":
                    checks.append(f"    {fn}_json(&{n})?;")
                elif n == "name":
                    checks.append(f"    {fn}_text(&{n})?;")
                    checks.append(f'    if {n}.trim().is_empty() {{ return Err("use a name of 1 or more bytes".into()); }}')
            chunks.append(
                f"fn {fn}_{suffix}({', '.join(args)}) -> Result<String, String> {{\n"
                + ("\n".join(checks) + "\n" if checks else "")
                + f"    {fn}_call(\"{blasto}\", \"{method}\", {path}, {body}, options)\n"
                + "}\n"
            )
        return "\n".join(chunks)

    # Fastmail speaks JMAP. The transport fills BLASTO_ACCOUNT from the session.
    to = fn + '_escape(&' + fn + '_field(&json, "to"))'
    subject = fn + '_escape(&' + fn + '_field(&json, "subject"))'
    body = fn + '_escape(&' + fn + '_field(&json, "body"))'
    query = fn + "_escape(&query)"
    ident = fn + "_id(&id)?"
    label = fn + "_id(&labelId)?"
    name_esc = fn + "_escape(&name)"

    def jmap_call(method: str, fmt: str, *args: str) -> str:
        return fn + '_jmap("' + method + '", ' + rust_json(fmt, *args) + ")"

    jmap = {
        "list_messages": jmap_call("Email/query", '{{"accountId":"BLASTO_ACCOUNT","filter":{{"text":"{}"}}}}', query),
        "list_threads": jmap_call("Thread/query", '{{"accountId":"BLASTO_ACCOUNT","filter":{{"text":"{}"}}}}', query),
        "get_message": jmap_call("Email/get", '{{"accountId":"BLASTO_ACCOUNT","ids":["{}"],"fetchAllBodyValues":true,"properties":["id","threadId","mailboxIds","from","to","subject","bodyValues","attachments"]}}', ident),
        "get_attachment": jmap_call("Email/get", '{{"accountId":"BLASTO_ACCOUNT","ids":["{}"],"properties":["attachments"]}}', ident),
        "list_drafts": jmap_call("Email/query", '{{"accountId":"BLASTO_ACCOUNT","filter":{{"inMailboxOtherThan":[],"hasKeyword":"$draft"}}}}'),
        "create_draft": jmap_call("Email/set", '{{"accountId":"BLASTO_ACCOUNT","create":{{"draft":{{"mailboxIds":{{"BLASTO_DRAFTS":true}},"keywords":{{"$draft":true}},"from":[],"to":[{{"email":"{}"}}],"subject":"{}","bodyValues":{{"body":{{"value":"{}"}}}},"textBody":[{{"partId":"body","type":"text/plain"}}]}}}}}}', to, subject, body),
        "update_draft": jmap_call("Email/set", '{{"accountId":"BLASTO_ACCOUNT","update":{{"{}":{{"subject":"{}","bodyValues":{{"body":{{"value":"{}"}}}}}}}}}}}}', ident, subject, body),
        "delete_draft": jmap_call("Email/set", '{{"accountId":"BLASTO_ACCOUNT","destroy":["{}"]}}', ident),
        "send": rust_json('{{"using":["urn:ietf:params:jmap:core","urn:ietf:params:jmap:mail","urn:ietf:params:jmap:submission"],"methodCalls":[["Email/set",{{"accountId":"BLASTO_ACCOUNT","create":{{"draft":{{"mailboxIds":{{"BLASTO_DRAFTS":true}},"keywords":{{"$draft":true,"$seen":true}},"to":[{{"email":"{}"}}],"subject":"{}","bodyValues":{{"body":{{"value":"{}"}}}},"textBody":[{{"partId":"body","type":"text/plain"}}]}}}},"c1"],["EmailSubmission/set",{{"accountId":"BLASTO_ACCOUNT","create":{{"send":{{"emailId":"#draft"}}}}}},"c2"]]}}', to, subject, body),
        "send_draft": jmap_call("EmailSubmission/set", '{{"accountId":"BLASTO_ACCOUNT","create":{{"send":{{"emailId":"{}"}}}}}}', ident),
        "list_labels": jmap_call("Mailbox/get", '{{"accountId":"BLASTO_ACCOUNT"}}'),
        "create_label": jmap_call("Mailbox/set", '{{"accountId":"BLASTO_ACCOUNT","create":{{"box":{{"name":"{}"}}}}}}', name_esc),
        "delete_label": jmap_call("Mailbox/set", '{{"accountId":"BLASTO_ACCOUNT","destroy":["{}"]}}', ident),
        "add_label": jmap_call("Email/set", '{{"accountId":"BLASTO_ACCOUNT","update":{{"{}":{{"mailboxIds/{}":true}}}}}}', ident, label),
        "remove_label": jmap_call("Email/set", '{{"accountId":"BLASTO_ACCOUNT","update":{{"{}":{{"mailboxIds/{}":null}}}}}}', ident, label),
        "mark_read": jmap_call("Email/set", '{{"accountId":"BLASTO_ACCOUNT","update":{{"{}":{{"keywords/$seen":true}}}}}}', ident),
        "mark_unread": jmap_call("Email/set", '{{"accountId":"BLASTO_ACCOUNT","update":{{"{}":{{"keywords/$seen":null}}}}}}', ident),
        "archive": jmap_call("Email/set", '{{"accountId":"BLASTO_ACCOUNT","update":{{"{}":{{"mailboxIds/BLASTO_ARCHIVE":true,"mailboxIds/BLASTO_INBOX":null}}}}}}', ident),
        "trash": jmap_call("Email/set", '{{"accountId":"BLASTO_ACCOUNT","update":{{"{}":{{"mailboxIds/BLASTO_TRASH":true,"mailboxIds/BLASTO_INBOX":null}}}}}}', ident),
        "delete_message": jmap_call("Email/set", '{{"accountId":"BLASTO_ACCOUNT","destroy":["{}"]}}', ident),
    }
    for blasto, suffix, inputs in EMAIL_OPS:
        args = [f"{n}: String" for n, _ in inputs] + [f"options: Blasto{ty}Options"]
        checks = []
        for n, k in inputs:
            if k == "query":
                checks.append(f"    {fn}_query(&{n})?;")
            elif k == "json":
                checks.append(f"    {fn}_mail(&{n})?;")
            elif n == "name":
                checks.append(f"    {fn}_text(&{n})?;")
            elif n in ("id", "attachmentId", "labelId"):
                checks.append(f"    {fn}_id(&{n})?;")
        chunks.append(
            f"fn {fn}_{suffix}({', '.join(args)}) -> Result<String, String> {{\n"
            + ("\n".join(checks) + "\n" if checks else "")
            + f"    {fn}_call(\"{blasto}\", \"POST\", \"/jmap/\".into(), {jmap[suffix]}, options)\n"
            + "}\n"
        )
    return "\n".join(chunks)


NATIVE_REST = r'''const {P}_WAIT: std::time::Duration = std::time::Duration::from_secs(__BLASTO_SECONDS__);

fn {fn}_transport(request: Blasto{Ty}Request) -> Result<String, String> {{
    use std::sync::mpsc::RecvTimeoutError;

    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {{
        let _ = sender.send({fn}_exchange(request));
    }});
    receiver
        .recv_timeout({P}_WAIT)
        .unwrap_or_else(|error| match error {{
            RecvTimeoutError::Timeout => Err(format!("{{}} took too long to answer", {P}_NAME)),
            RecvTimeoutError::Disconnected => Err(format!("the {{}} call failed", {P}_NAME)),
        }})
}}

fn {fn}_client() -> Option<&'static reqwest::blocking::Client> {{
    static CLIENT: std::sync::OnceLock<Option<reqwest::blocking::Client>> =
        std::sync::OnceLock::new();
    CLIENT
        .get_or_init(|| {{
            reqwest::blocking::Client::builder()
                .timeout({P}_WAIT)
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .ok()
        }})
        .as_ref()
}}

fn {fn}_env(key: &str) -> Result<String, String> {{
    std::env::var(key)
        .ok()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("missing environment variable {{key}}"))
}}

fn {fn}_base(url_env: Option<&str>) -> Result<String, String> {{
    let key = url_env.unwrap_or({P}_URL);
    match std::env::var(key).ok().filter(|value| !value.is_empty()) {{
        Some(url) => {{
            let url = url.trim_end_matches('/').to_owned();
            let local = url.starts_with("http://127.0.0.1")
                || url.starts_with("http://localhost")
                || url.starts_with("http://[::1]");
            if url.starts_with("https://") || local {{
                Ok(url)
            }} else {{
                Err(format!("environment variable {{key}} is not an https address"))
            }}
        }}
        None if url_env.is_some() => Err(format!("missing environment variable {{key}}")),
        None if !{P}_BASE.is_empty() => Ok({P}_BASE.to_owned()),
        None => Err(format!("missing environment variable {{{P}_URL}}")),
    }}
}}

fn {fn}_b64(text: &str) -> String {{
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes = text.as_bytes();
    let mut out = String::new();
    for chunk in bytes.chunks(3) {{
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(char::from(TABLE[((n >> 18) & 63) as usize]));
        out.push(char::from(TABLE[((n >> 12) & 63) as usize]));
        if chunk.len() > 1 {{
            out.push(char::from(TABLE[((n >> 6) & 63) as usize]));
        }} else {{
            out.push('=');
        }}
        if chunk.len() > 2 {{
            out.push(char::from(TABLE[(n & 63) as usize]));
        }} else {{
            out.push('=');
        }}
    }}
    out
}}

fn {fn}_exchange(request: Blasto{Ty}Request) -> Result<String, String> {{
    use std::io::Read;

    let token_key = request.token_env.unwrap_or({P}_TOKEN);
    let token = {fn}_env(token_key)?;
    if !{fn}_valid_token(&token) {{
        return Err(format!("environment variable {{token_key}} is not a valid token"));
    }}
    let url = format!("{{}}{{}}", {fn}_base(request.url_env)?, request.path);
    let client = {fn}_client().ok_or("could not start the HTTP client")?;
    let method = reqwest::Method::from_bytes(request.method.as_bytes())
        .map_err(|_| "unsupported HTTP method")?;
    let mut call = client.request(method, url).header("User-Agent", "blasto");
    if {P}_AUTH == "basic" {{
        call = call.header("Authorization", format!("Basic {{}}", {fn}_b64(&token)));
    }} else {{
        call = call.header("Authorization", format!("Bearer {{token}}"));
    }}
    if !request.body.is_empty() {{
        call = call
            .header("Content-Type", "application/json")
            .body(request.body.clone());
    }}
    let mut reply = call.send().map_err(|error| {{
        if error.is_timeout() {{
            format!("{{}} took too long to answer", {P}_NAME)
        }} else if error.is_connect() {{
            format!("could not connect to {{}}", {P}_NAME)
        }} else {{
            format!("the {{}} call failed", {P}_NAME)
        }}
    }})?;
    let status = reply.status();
    let mut bytes = Vec::new();
    reply
        .read_to_end(&mut bytes)
        .map_err(|_| "could not read the reply")?;
    if bytes.len() > {P}_LIMIT {{
        return Err("the reply exceeds 1 MiB".into());
    }}
    if !status.is_success() {{
        return Err({fn}_rejected(status.as_u16()));
    }}
    if bytes.is_empty() {{
        return Ok("OK".into());
    }}
    String::from_utf8(bytes)
        .ok()
        .filter(|text| !text.contains('\0'))
        .ok_or_else(|| "the reply is not UTF-8 text".into())
}}
'''


WORKER_RS = r'''fn {fn}_transport(request: Blasto{Ty}Request) -> Result<String, String> {{
    blasto_std_host(&{fn}_message(&request)).map_err({fn}_reply)
}}

fn {fn}_reply(reason: String) -> String {{
    let parts = reason.strip_prefix("HTTP ").and_then(|rest| rest.split_once(' '));
    match parts.map(|(status, _)| status.parse::<u16>()) {{
        Some(Ok(status)) => {fn}_rejected(status),
        _ => reason,
    }}
}}

fn {fn}_message(request: &Blasto{Ty}Request) -> String {{
    format!(
        r#"{{{{"module":"{name}","action":{{}},"method":{{}},"path":{{}},"body":{{}},"token":{{}},"urlEnv":{{}},"base":{{}},"auth":{{}}}}}}"#,
        quoted(request.action),
        quoted(request.method),
        quoted(&request.path),
        quoted(&request.body),
        quoted(request.token_env.unwrap_or({P}_TOKEN)),
        quoted(request.url_env.unwrap_or({P}_URL)),
        quoted({P}_BASE),
        quoted({P}_AUTH)
    )
}}
'''


WORKER_JS = r'''async function host_{name}(request, env) {{
  const maxBytes = 1024 * 1024
  const {{ action, method, path, body, token, urlEnv, base, auth }} = request
  const secret = env?.[token]
  if (typeof secret !== 'string' || !secret) return `!missing environment variable ${{token}}`
  if (!/^[!-~]+$/.test(secret)) return `!environment variable ${{token}} is not a valid token`
  const named = env?.[urlEnv]
  let root = (typeof named === 'string' && named) ? named : base
  if (!root) return `!missing environment variable ${{urlEnv}}`
  root = String(root).replace(/\/$/, '')
  const local = root.startsWith('http://127.0.0.1') || root.startsWith('http://localhost')
  if (!root.startsWith('https://') && !local) return `!environment variable ${{urlEnv}} is not an https address`
  const headers = {{ 'User-Agent': 'blasto' }}
  if (auth === 'basic') headers.Authorization = 'Basic ' + btoa(secret)
  else headers.Authorization = 'Bearer ' + secret
  if (body) headers['Content-Type'] = 'application/json'
  try {{
    const response = await fetch(root + path, {{
      method,
      headers,
      body: body || undefined,
      redirect: 'manual',
      signal: AbortSignal.timeout(30000),
    }})
    if (!response.ok) return `!HTTP ${{response.status}} `
    const text = await response.text()
    if (text.length > maxBytes) return '!the reply exceeds 1 MiB'
    return '=' + (text || 'OK')
  }} catch (error) {{
    return error?.name === 'TimeoutError'
      ? '!{title} took too long to answer'
      : '!the {title} call failed'
  }}
}}
'''


FASTMAIL_NATIVE_PREP = r'''    let client = blasto_fastmail_client().ok_or("could not start the HTTP client")?;
    let base = blasto_fastmail_base(request.url_env)?;
    let mut path = request.path.clone();
    let mut body = request.body.clone();
    if body.contains("BLASTO_ACCOUNT") {
        let session_url = format!("{}/jmap/session", base);
        let mut session = client
            .request(reqwest::Method::from_bytes(b"GET").map_err(|_| "unsupported HTTP method")?, session_url)
            .header("User-Agent", "blasto")
            .header("Authorization", format!("Bearer {token}"))
            .send()
            .map_err(|_| "could not connect to Fastmail")?;
        let mut session_bytes = Vec::new();
        session.read_to_end(&mut session_bytes).map_err(|_| "could not read the reply")?;
        let session_text = String::from_utf8(session_bytes).unwrap_or_default();
        let account = session_text
            .split("urn:ietf:params:jmap:mail")
            .nth(1)
            .and_then(|rest| rest.split('"').nth(1))
            .unwrap_or("u")
            .to_owned();
        body = body.replace("BLASTO_ACCOUNT", &account);
        let boxes = format!(
            r#"{{"using":["urn:ietf:params:jmap:core","urn:ietf:params:jmap:mail"],"methodCalls":[["Mailbox/get",{{"accountId":"{account}"}},"m"]]}}"#
        );
        if let Ok(mut reply) = client
            .request(reqwest::Method::from_bytes(b"POST").map_err(|_| "unsupported HTTP method")?, format!("{}/jmap/", base))
            .header("User-Agent", "blasto")
            .header("Authorization", format!("Bearer {token}"))
            .header("Content-Type", "application/json")
            .body(boxes)
            .send()
        {
            let mut box_bytes = Vec::new();
            let _ = reply.read_to_end(&mut box_bytes);
            let box_text = String::from_utf8(box_bytes).unwrap_or_default();
            for (role, key) in [
                ("inbox", "BLASTO_INBOX"),
                ("drafts", "BLASTO_DRAFTS"),
                ("archive", "BLASTO_ARCHIVE"),
                ("trash", "BLASTO_TRASH"),
            ] {
                let marker = format!("\"role\":\"{role}\"");
                let id = box_text
                    .split(&marker)
                    .next()
                    .and_then(|before| before.rsplit("\"id\":\"").next())
                    .and_then(|rest| rest.split('"').next())
                    .filter(|id| !id.is_empty() && *id != box_text)
                    .unwrap_or(role);
                body = body.replace(key, id);
            }
        } else {
            body = body
                .replace("BLASTO_INBOX", "inbox")
                .replace("BLASTO_DRAFTS", "drafts")
                .replace("BLASTO_ARCHIVE", "archive")
                .replace("BLASTO_TRASH", "trash");
        }
        path = "/jmap/".into();
    }
    let url = format!("{}{}", base, path);'''

FASTMAIL_WORKER_PREP = r'''  if (body) headers['Content-Type'] = 'application/json'
  let payload = body
  let place = path
  if (payload && payload.includes('BLASTO_ACCOUNT')) {
    const session = await fetch(root + '/jmap/session', { headers, redirect: 'manual' })
    const sessionText = await session.text()
    const mail = sessionText.split('urn:ietf:params:jmap:mail')[1] || ''
    const account = (mail.split('"')[1]) || 'u'
    payload = payload.replaceAll('BLASTO_ACCOUNT', account)
    try {
      const boxes = await fetch(root + '/jmap/', {
        method: 'POST',
        headers,
        body: JSON.stringify({ using: ['urn:ietf:params:jmap:core', 'urn:ietf:params:jmap:mail'], methodCalls: [['Mailbox/get', { accountId: account }, 'm']] }),
        redirect: 'manual',
      })
      const boxText = await boxes.text()
      for (const [role, key] of [['inbox', 'BLASTO_INBOX'], ['drafts', 'BLASTO_DRAFTS'], ['archive', 'BLASTO_ARCHIVE'], ['trash', 'BLASTO_TRASH']]) {
        const marker = '"role":"' + role + '"'
        const at = boxText.indexOf(marker)
        let id = role
        if (at > 0) {
          const before = boxText.slice(0, at)
          const idAt = before.lastIndexOf('"id":"')
          if (idAt >= 0) id = before.slice(idAt + 6).split('"')[0]
        }
        payload = payload.replaceAll(key, id)
      }
    } catch (_) {
      payload = payload.replaceAll('BLASTO_INBOX', 'inbox').replaceAll('BLASTO_DRAFTS', 'drafts').replaceAll('BLASTO_ARCHIVE', 'archive').replaceAll('BLASTO_TRASH', 'trash')
    }
    place = '/jmap/'
  }
  try {
    const response = await fetch(root + place, {
      method,
      headers,
      body: payload || undefined,'''


def fill(template: str, mod: dict) -> str:
    return template.format(
        P=prefix(mod["name"]),
        Ty=pascal(mod["name"]),
        fn=rust_fn(mod["name"]),
        name=mod["name"],
        title=mod["title"],
        base=mod["base"],
        token=mod["token"],
        url_env=mod["url_env"],
        auth=mod["auth"],
    )


IMAP_RUNTIME = r'''const BLASTO_IMAP_LIMIT: usize = 1024 * 1024;
const BLASTO_IMAP_TOKEN: &str = "IMAP_PASSWORD";
const BLASTO_IMAP_URL: &str = "IMAP_URL";
const BLASTO_IMAP_USER: &str = "IMAP_USER";

#[derive(Default)]
struct BlastoImapOptions {
    token_env: Option<&'static str>,
    url_env: Option<&'static str>,
    user_env: Option<&'static str>,
}

struct BlastoImapRequest {
    action: &'static str,
    body: String,
    token_env: Option<&'static str>,
    url_env: Option<&'static str>,
    user_env: Option<&'static str>,
}

fn blasto_imap_id(id: &str) -> Result<String, String> {
    let allowed = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'@');
    if id.is_empty() || id.len() > 256 || !id.bytes().all(allowed) {
        return Err("use an ID from the mailbox, not a path or a web address".into());
    }
    Ok(id.to_owned())
}

fn blasto_imap_query(query: &str) -> Result<(), String> {
    if query.len() > 4096 || query.contains(['\0', '\r', '\n']) {
        return Err("use a search of up to 4096 bytes".into());
    }
    Ok(())
}

fn blasto_imap_json(json: &str) -> Result<(), String> {
    let trimmed = json.trim();
    if trimmed.len() > BLASTO_IMAP_LIMIT || !trimmed.starts_with('{') || json.contains('\0') {
        return Err("write a JSON object or list of up to 1 MiB".into());
    }
    Ok(())
}

fn blasto_imap_mail(json: &str) -> Result<String, String> {
    blasto_imap_json(json)?;
    if !json.contains("\"to\"") || !json.contains("\"subject\"") || !json.contains("\"body\"") {
        return Err("write JSON with to, subject and body".into());
    }
    Ok(json.to_owned())
}

fn blasto_imap_dispatch(action: &'static str, body: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_transport(BlastoImapRequest {
        action,
        body,
        token_env: options.token_env,
        url_env: options.url_env,
        user_env: options.user_env,
    })
}

fn blasto_imap_list_messages(query: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_query(&query)?;
    blasto_imap_dispatch("listMessages", query, options)
}
fn blasto_imap_list_threads(query: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_query(&query)?;
    blasto_imap_dispatch("listThreads", query, options)
}
fn blasto_imap_get_message(id: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("getMessage", blasto_imap_id(&id)?, options)
}
fn blasto_imap_get_attachment(id: String, attachment_id: String, options: BlastoImapOptions) -> Result<String, String> {
    let body = format!("{} {}", blasto_imap_id(&id)?, blasto_imap_id(&attachment_id)?);
    blasto_imap_dispatch("getAttachment", body, options)
}
fn blasto_imap_list_drafts(options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("listDrafts", String::new(), options)
}
fn blasto_imap_create_draft(json: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("createDraft", blasto_imap_mail(&json)?, options)
}
fn blasto_imap_update_draft(id: String, json: String, options: BlastoImapOptions) -> Result<String, String> {
    let body = format!("{}\n{}", blasto_imap_id(&id)?, blasto_imap_mail(&json)?);
    blasto_imap_dispatch("updateDraft", body, options)
}
fn blasto_imap_delete_draft(id: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("deleteDraft", blasto_imap_id(&id)?, options)
}
fn blasto_imap_send(json: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("send", blasto_imap_mail(&json)?, options)
}
fn blasto_imap_send_draft(id: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("sendDraft", blasto_imap_id(&id)?, options)
}
fn blasto_imap_list_labels(options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("listLabels", String::new(), options)
}
fn blasto_imap_create_label(name: String, options: BlastoImapOptions) -> Result<String, String> {
    if name.trim().is_empty() || name.len() > 256 || name.contains(['\0', '\r', '\n']) {
        return Err("use a name of 1 or more bytes".into());
    }
    blasto_imap_dispatch("createLabel", name, options)
}
fn blasto_imap_delete_label(id: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("deleteLabel", blasto_imap_id(&id)?, options)
}
fn blasto_imap_add_label(id: String, label_id: String, options: BlastoImapOptions) -> Result<String, String> {
    let body = format!("{} {}", blasto_imap_id(&id)?, blasto_imap_id(&label_id)?);
    blasto_imap_dispatch("addLabel", body, options)
}
fn blasto_imap_remove_label(id: String, label_id: String, options: BlastoImapOptions) -> Result<String, String> {
    let body = format!("{} {}", blasto_imap_id(&id)?, blasto_imap_id(&label_id)?);
    blasto_imap_dispatch("removeLabel", body, options)
}
fn blasto_imap_mark_read(id: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("markRead", blasto_imap_id(&id)?, options)
}
fn blasto_imap_mark_unread(id: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("markUnread", blasto_imap_id(&id)?, options)
}
fn blasto_imap_archive(id: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("archive", blasto_imap_id(&id)?, options)
}
fn blasto_imap_trash(id: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("trash", blasto_imap_id(&id)?, options)
}
fn blasto_imap_delete_message(id: String, options: BlastoImapOptions) -> Result<String, String> {
    blasto_imap_dispatch("deleteMessage", blasto_imap_id(&id)?, options)
}
'''


IMAP_NATIVE = r'''const BLASTO_IMAP_WAIT: std::time::Duration = std::time::Duration::from_secs(__BLASTO_SECONDS__);

fn blasto_imap_transport(request: BlastoImapRequest) -> Result<String, String> {
    use std::sync::mpsc::RecvTimeoutError;
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(blasto_imap_exchange(request));
    });
    receiver.recv_timeout(BLASTO_IMAP_WAIT).unwrap_or_else(|error| match error {
        RecvTimeoutError::Timeout => Err("IMAP took too long to answer".into()),
        RecvTimeoutError::Disconnected => Err("the IMAP call failed".into()),
    })
}

fn blasto_imap_env(key: &str) -> Result<String, String> {
    std::env::var(key)
        .ok()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("missing environment variable {key}"))
}

struct BlastoImapConn {
    reader: std::io::BufReader<std::net::TcpStream>,
}

impl BlastoImapConn {
    fn open(url: &str) -> Result<Self, String> {
        let url = url.trim().trim_start_matches("imap://").trim_start_matches("imaps://");
        let (host, port) = match url.rsplit_once(':') {
            Some((host, port)) if port.chars().all(|c| c.is_ascii_digit()) => {
                (host.to_owned(), port.parse::<u16>().unwrap_or(143))
            }
            _ => (url.to_owned(), 143),
        };
        let stream = std::net::TcpStream::connect((host.as_str(), port))
            .map_err(|_| "could not connect to IMAP")?;
        stream.set_read_timeout(Some(BLASTO_IMAP_WAIT)).ok();
        stream.set_write_timeout(Some(BLASTO_IMAP_WAIT)).ok();
        let mut conn = Self { reader: std::io::BufReader::new(stream) };
        conn.read_line()?;
        Ok(conn)
    }

    fn read_line(&mut self) -> Result<String, String> {
        use std::io::BufRead;
        let mut line = String::new();
        self.reader.read_line(&mut line).map_err(|_| "could not read the IMAP reply")?;
        if line.len() > BLASTO_IMAP_LIMIT {
            return Err("the reply exceeds 1 MiB".into());
        }
        Ok(line)
    }

    fn cmd(&mut self, tag: &str, command: &str) -> Result<String, String> {
        use std::io::Write;
        let stream = self.reader.get_mut();
        write!(stream, "{tag} {command}\r\n").map_err(|_| "the IMAP call failed")?;
        self.finish(tag)
    }

    fn append(&mut self, tag: &str, folder: &str, literal: &str) -> Result<String, String> {
        use std::io::Write;
        let stream = self.reader.get_mut();
        write!(stream, "{tag} APPEND {folder} {{{}}}\r\n", literal.len())
            .map_err(|_| "the IMAP call failed")?;
        loop {
            let line = self.read_line()?;
            if line.starts_with('+') {
                break;
            }
            if line.starts_with(tag) {
                return Err("IMAP rejected the request".into());
            }
        }
        let stream = self.reader.get_mut();
        write!(stream, "{literal}\r\n").map_err(|_| "the IMAP call failed")?;
        self.finish(tag)
    }

    fn finish(&mut self, tag: &str) -> Result<String, String> {
        let mut out = String::new();
        loop {
            let line = self.read_line()?;
            out.push_str(&line);
            if out.len() > BLASTO_IMAP_LIMIT {
                return Err("the reply exceeds 1 MiB".into());
            }
            if line.starts_with(tag) {
                if line.contains(" OK") {
                    return Ok(out);
                }
                return Err("IMAP rejected the request".into());
            }
        }
    }
}

fn blasto_imap_exchange(request: BlastoImapRequest) -> Result<String, String> {
    let url = blasto_imap_env(request.url_env.unwrap_or(BLASTO_IMAP_URL))?;
    let user = blasto_imap_env(request.user_env.unwrap_or(BLASTO_IMAP_USER))?;
    let pass = blasto_imap_env(request.token_env.unwrap_or(BLASTO_IMAP_TOKEN))?;
    let mut conn = BlastoImapConn::open(&url)?;
    conn.cmd("a1", &format!("LOGIN \"{}\" \"{}\"", user.replace('"', ""), pass.replace('"', "")))?;
    match request.action {
        "listLabels" => {
            let reply = conn.cmd("a2", "LIST \"\" *")?;
            Ok(reply)
        }
        "createLabel" => {
            conn.cmd("a2", &format!("CREATE \"{}\"", request.body))?;
            Ok("OK".into())
        }
        "deleteLabel" => {
            conn.cmd("a2", &format!("DELETE \"{}\"", request.body))?;
            Ok("OK".into())
        }
        "listDrafts" => {
            conn.cmd("a2", "SELECT Drafts")?;
            let reply = conn.cmd("a3", "SEARCH ALL")?;
            Ok(reply)
        }
        "createDraft" | "updateDraft" => {
            let literal = request.body.replace('\n', "\r\n");
            conn.append("a2", "Drafts", &literal)?;
            Ok("OK".into())
        }
        "deleteDraft" => {
            conn.cmd("a2", "SELECT Drafts")?;
            conn.cmd("a3", &format!("STORE {} +FLAGS (\\Deleted)", request.body))?;
            conn.cmd("a4", "EXPUNGE")?;
            Ok("OK".into())
        }
        "deleteMessage" => {
            conn.cmd("a2", "SELECT INBOX")?;
            conn.cmd("a3", &format!("STORE {} +FLAGS (\\Deleted)", request.body))?;
            conn.cmd("a4", "EXPUNGE")?;
            Ok("OK".into())
        }
        "send" => {
            // Keep a copy in Sent. Use blasto:smtp to deliver the message.
            let literal = request.body.replace('\n', "\r\n");
            conn.append("a2", "Sent", &literal)?;
            Ok("OK".into())
        }
        "sendDraft" => {
            conn.cmd("a2", "SELECT Drafts")?;
            let fetched = conn.cmd("a3", &format!("FETCH {} (RFC822)", request.body))?;
            let literal = fetched.replace('\n', "\r\n");
            conn.append("a4", "Sent", &literal)?;
            conn.cmd("a5", &format!("STORE {} +FLAGS (\\Deleted)", request.body))?;
            conn.cmd("a6", "EXPUNGE")?;
            Ok("OK".into())
        }
        "getMessage" | "getAttachment" => {
            conn.cmd("a2", "SELECT INBOX")?;
            let id = request.body.split_whitespace().next().unwrap_or("1");
            let reply = conn.cmd("a3", &format!("FETCH {id} (RFC822 FLAGS BODY[])"))?;
            Ok(reply)
        }
        "markRead" => {
            conn.cmd("a2", "SELECT INBOX")?;
            conn.cmd("a3", &format!("STORE {} +FLAGS (\\Seen)", request.body))?;
            Ok("OK".into())
        }
        "markUnread" => {
            conn.cmd("a2", "SELECT INBOX")?;
            conn.cmd("a3", &format!("STORE {} -FLAGS (\\Seen)", request.body))?;
            Ok("OK".into())
        }
        "archive" | "addLabel" => {
            conn.cmd("a2", "SELECT INBOX")?;
            let mut parts = request.body.split_whitespace();
            let id = parts.next().unwrap_or("1");
            let folder = parts.next().unwrap_or("Archive");
            conn.cmd("a3", &format!("COPY {id} {folder}"))?;
            conn.cmd("a4", &format!("STORE {id} +FLAGS (\\Deleted)"))?;
            conn.cmd("a5", "EXPUNGE")?;
            Ok("OK".into())
        }
        "trash" | "removeLabel" => {
            conn.cmd("a2", "SELECT INBOX")?;
            let id = request.body.split_whitespace().next().unwrap_or("1");
            conn.cmd("a3", &format!("COPY {id} Trash"))?;
            conn.cmd("a4", &format!("STORE {id} +FLAGS (\\Deleted)"))?;
            conn.cmd("a5", "EXPUNGE")?;
            Ok("OK".into())
        }
        _ => {
            conn.cmd("a2", "SELECT INBOX")?;
            let search = if request.body.trim().is_empty() {
                "ALL".into()
            } else {
                format!("TEXT \"{}\"", request.body.replace('"', ""))
            };
            let found = conn.cmd("a3", &format!("SEARCH {search}"))?;
            Ok(found)
        }
    }
}
'''


SMTP_RUNTIME = r'''const BLASTO_SMTP_LIMIT: usize = 1024 * 1024;
const BLASTO_SMTP_TOKEN: &str = "SMTP_PASSWORD";
const BLASTO_SMTP_URL: &str = "SMTP_URL";
const BLASTO_SMTP_USER: &str = "SMTP_USER";

#[derive(Default)]
struct BlastoSmtpOptions {
    token_env: Option<&'static str>,
    url_env: Option<&'static str>,
    user_env: Option<&'static str>,
}

struct BlastoSmtpRequest {
    action: &'static str,
    body: String,
    token_env: Option<&'static str>,
    url_env: Option<&'static str>,
    user_env: Option<&'static str>,
}

fn blasto_smtp_mail(json: &str) -> Result<String, String> {
    let trimmed = json.trim();
    if trimmed.len() > BLASTO_SMTP_LIMIT || !trimmed.starts_with('{') || json.contains('\0') {
        return Err("write a JSON object or list of up to 1 MiB".into());
    }
    if !json.contains("\"to\"") || !json.contains("\"subject\"") || !json.contains("\"body\"") {
        return Err("write JSON with to, subject and body".into());
    }
    Ok(json.to_owned())
}

fn blasto_smtp_send(json: String, options: BlastoSmtpOptions) -> Result<String, String> {
    blasto_smtp_go("send", json, options)
}
fn blasto_smtp_reply(json: String, options: BlastoSmtpOptions) -> Result<String, String> {
    blasto_smtp_go("reply", json, options)
}
fn blasto_smtp_forward(json: String, options: BlastoSmtpOptions) -> Result<String, String> {
    blasto_smtp_go("forward", json, options)
}

fn blasto_smtp_go(action: &'static str, json: String, options: BlastoSmtpOptions) -> Result<String, String> {
    let body = blasto_smtp_mail(&json)?;
    if action == "reply" && !body.contains("\"inReplyTo\"") {
        return Err("write JSON with to, subject, body and inReplyTo".into());
    }
    blasto_smtp_transport(BlastoSmtpRequest {
        action,
        body,
        token_env: options.token_env,
        url_env: options.url_env,
        user_env: options.user_env,
    })
}
'''


SMTP_NATIVE = r'''const BLASTO_SMTP_WAIT: std::time::Duration = std::time::Duration::from_secs(__BLASTO_SECONDS__);

fn blasto_smtp_transport(request: BlastoSmtpRequest) -> Result<String, String> {
    use std::sync::mpsc::RecvTimeoutError;
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(blasto_smtp_exchange(request));
    });
    receiver.recv_timeout(BLASTO_SMTP_WAIT).unwrap_or_else(|error| match error {
        RecvTimeoutError::Timeout => Err("SMTP took too long to answer".into()),
        RecvTimeoutError::Disconnected => Err("the SMTP call failed".into()),
    })
}

fn blasto_smtp_env(key: &str) -> Result<String, String> {
    std::env::var(key)
        .ok()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("missing environment variable {key}"))
}

fn blasto_smtp_field(json: &str, name: &str) -> String {
    let key = format!("\"{name}\"");
    let Some(at) = json.find(&key) else { return String::new() };
    let rest = json[at + key.len()..].trim_start_matches([':', ' ', '\n']);
    if let Some(text) = rest.strip_prefix('"') {
        text.split('"').next().unwrap_or("").to_owned()
    } else {
        String::new()
    }
}

fn blasto_smtp_exchange(request: BlastoSmtpRequest) -> Result<String, String> {
    use std::io::{BufRead, BufReader, Write};
    let url = blasto_smtp_env(request.url_env.unwrap_or(BLASTO_SMTP_URL))?;
    let user = blasto_smtp_env(request.user_env.unwrap_or(BLASTO_SMTP_USER))?;
    let pass = blasto_smtp_env(request.token_env.unwrap_or(BLASTO_SMTP_TOKEN))?;
    let url = url.trim().trim_start_matches("smtp://");
    let (host, port) = match url.rsplit_once(':') {
        Some((host, port)) if port.chars().all(|c| c.is_ascii_digit()) => {
            (host.to_owned(), port.parse::<u16>().unwrap_or(25))
        }
        _ => (url.to_owned(), 25),
    };
    let stream = std::net::TcpStream::connect((host.as_str(), port))
        .map_err(|_| "could not connect to SMTP")?;
    stream.set_read_timeout(Some(BLASTO_SMTP_WAIT)).ok();
    stream.set_write_timeout(Some(BLASTO_SMTP_WAIT)).ok();
    let mut reader = BufReader::new(stream);
    let mut read = |reader: &mut BufReader<std::net::TcpStream>| -> Result<String, String> {
        let mut line = String::new();
        reader.read_line(&mut line).map_err(|_| "could not read the SMTP reply")?;
        Ok(line)
    };
    let mut expect = |reader: &mut BufReader<std::net::TcpStream>, code: &str| -> Result<(), String> {
        let line = {
            let mut line = String::new();
            reader.read_line(&mut line).map_err(|_| "could not read the SMTP reply")?;
            line
        };
        if line.starts_with(code) { Ok(()) } else { Err("SMTP rejected the request".into()) }
    };
    expect(&mut reader, "220")?;
    write!(reader.get_mut(), "EHLO blasto\r\n").map_err(|_| "the SMTP call failed")?;
    loop {
        let line = read(&mut reader)?;
        if line.len() < 4 || line.as_bytes()[3] != b'-' { break; }
    }
    write!(reader.get_mut(), "AUTH PLAIN {}\r\n", {
        let raw = format!("\0{user}\0{pass}");
        // The password never appears in a reason.
        let mut out = String::new();
        const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        for chunk in raw.as_bytes().chunks(3) {
            let n = (u32::from(chunk[0]) << 16)
                | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
                | u32::from(*chunk.get(2).unwrap_or(&0));
            out.push(char::from(TABLE[((n >> 18) & 63) as usize]));
            out.push(char::from(TABLE[((n >> 12) & 63) as usize]));
            out.push(if chunk.len() > 1 { char::from(TABLE[((n >> 6) & 63) as usize]) } else { '=' });
            out.push(if chunk.len() > 2 { char::from(TABLE[(n & 63) as usize]) } else { '=' });
        }
        out
    }).map_err(|_| "the SMTP call failed")?;
    expect(&mut reader, "235")?;
    let mut from = blasto_smtp_field(&request.body, "from");
    if from.is_empty() {
        from = user.clone();
    }
    let to = blasto_smtp_field(&request.body, "to");
    let subject = blasto_smtp_field(&request.body, "subject");
    let body = blasto_smtp_field(&request.body, "body");
    let reply_to = blasto_smtp_field(&request.body, "inReplyTo");
    let filename = blasto_smtp_field(&request.body, "filename");
    let mime_type = blasto_smtp_field(&request.body, "mimeType");
    let content = blasto_smtp_field(&request.body, "contentBase64");
    write!(reader.get_mut(), "MAIL FROM:<{from}>\r\n").map_err(|_| "the SMTP call failed")?;
    expect(&mut reader, "250")?;
    write!(reader.get_mut(), "RCPT TO:<{to}>\r\n").map_err(|_| "the SMTP call failed")?;
    expect(&mut reader, "250")?;
    write!(reader.get_mut(), "DATA\r\n").map_err(|_| "the SMTP call failed")?;
    expect(&mut reader, "354")?;
    let mut message = format!("From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\n");
    if !reply_to.is_empty() {
        message.push_str(&format!("In-Reply-To: {reply_to}\r\nReferences: {reply_to}\r\n"));
    }
    if request.action == "forward" {
        message.push_str("X-Blasto-Forward: yes\r\n");
    }
    if !filename.is_empty() && !content.is_empty() {
        let kind = if mime_type.is_empty() { "application/octet-stream" } else { mime_type.as_str() };
        message.push_str(&format!(
            "MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=blasto\r\n\r\n--blasto\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{body}\r\n--blasto\r\nContent-Type: {kind}; name=\"{filename}\"\r\nContent-Disposition: attachment; filename=\"{filename}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n{content}\r\n--blasto--\r\n"
        ));
    } else {
        message.push_str(&format!("\r\n{body}\r\n"));
    }
    message.push_str(".\r\n");
    write!(reader.get_mut(), "{message}").map_err(|_| "the SMTP call failed")?;
    expect(&mut reader, "250")?;
    write!(reader.get_mut(), "QUIT\r\n").ok();
    Ok("OK".into())
}
'''


def ops_for(mod: dict):
    if mod["kind"] == "email":
        return [(a, b, c) for a, b, c in EMAIL_OPS]
    if mod["kind"] == "imap":
        return [(a, b, c) for a, b, c in IMAP_OPS]
    if mod["kind"] == "smtp":
        return SMTP_OPS
    return rest_ops(mod)


def write_docs(mod: dict, ops: list) -> str:
    name = mod["name"]
    first = ops[0][0]
    sample = ""
    if ops[0][2]:
        kind = ops[0][2][0][1]
        sample = '"tea"' if kind == "query" else ('\'{"to":"sam@cafe.test","subject":"Hi","body":"Tea"}\'' if kind == "json" else '"abc123"')
        if ops[0][2][0][0] in ("name", "range", "table"):
            sample = '"today"'
        if len(ops[0][2]) > 1:
            extras = []
            for n, k in ops[0][2][1:]:
                extras.append('"today"' if k != "json" else '\'{"fields":{}}\'')
            sample = ", ".join([sample, *extras])
    worker = (
        "It works in native programs, servers and Cloudflare Workers."
        if mod["worker"]
        else "It works in native programs and servers. A Worker cannot open this connection."
    )
    rows = "\n".join(f"| `{op[0]}` | JSON text or `OK`. |" for op in ops)
    extra_opts = ""
    if mod["kind"] in ("imap", "smtp"):
        extra_opts = f'| `userEnv` | `"{"IMAP_USER" if name=="imap" else "SMTP_USER"}"` | The variable with the user name. |\n'
    mail_help = ""
    if mod["kind"] in ("email", "imap", "smtp"):
        mail_help = (
            "\nTo send or save a draft, pass JSON with `to`, `subject` and `body`. "
            "Add `inReplyTo` for a reply, and `attachments` with `filename`, `mimeType` and `contentBase64` for a file.\n"
        )
        if name == "imap":
            mail_help += "\nIMAP keeps a copy in Sent. Use [`blasto:smtp`](smtp.md) to deliver the message.\n"
        if name == "smtp":
            mail_help += "\nSMTP sends mail. Use [`blasto:imap`](imap.md) to read the inbox, save drafts and move messages.\n"
    url_help = (
        f'`{mod["url_env"]}`'
        if not mod["base"]
        else f'`{mod["url_env"]}`, or `{mod["base"]}` when that variable is empty'
    )
    call = f"{first}({sample})" if sample else f"{first}()"
    opt_call = f"{first}({sample + ', ' if sample else ''}{{ urlEnv: \"{mod['url_env']}\", tokenEnv: \"{mod['token']}\" }})"
    file = "mail.blasto" if mod["kind"] in ("email", "imap", "smtp") else f"{name}.blasto"
    binary = "mail" if file == "mail.blasto" else name
    secret = (
        "You need a password in an environment variable. Blasto never accepts a password in a `.blasto` file."
        if mod["kind"] in ("imap", "smtp")
        else "You need a token in an environment variable. Blasto never accepts a token in a `.blasto` file."
    )
    exports = f'export {mod["token"]}=\'your-token\''
    if mod["kind"] in ("imap", "smtp"):
        user = "IMAP_USER" if name == "imap" else "SMTP_USER"
        exports = (
            f'export {mod["url_env"]}=\'127.0.0.1:1143\'\n'
            f'export {user}=\'cafe\'\n'
            f'export {mod["token"]}=\'your-password\''
        )
        if name == "smtp":
            exports = exports.replace("1143", "1025")
    server_help = (
        "Set `urlEnv` to the name of a variable that holds `host:port`. Tests can use `127.0.0.1` with a port."
        if mod["kind"] in ("imap", "smtp")
        else "Set `urlEnv` to the name of a variable that holds the base address. Tests can use `http://127.0.0.1` with a port. A live service must use `https`."
    )
    return f'''# {mod["title"]}

**Source preview.** {mod["blurb"]}

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

{worker}

## Try a call

Save this program as `{file}`.

```text
import {{ {first} }} from "blasto:{name}";

function main(): void {{
    console.log({call});
}}
```

{secret}

```sh
target/release/blasto build {file} -o {binary}
{exports}
./{binary}
```

No AI is involved.
{mail_help}
## Point at a test server

{server_help}

```text
{opt_call}
```

## Function reference

| Function | Result |
| --- | --- |
{rows}

Every function returns a `string` and accepts options in braces at the end.

| Option | Default | Use |
| --- | --- | --- |
| `tokenEnv` | `"{mod["token"]}"` | The variable with the access token or password. |
| `urlEnv` | `"{mod["url_env"]}"` | The variable with the base address. Default host: {url_help}. |
{extra_opts}
`blasto test` never opens a connection. Every call fails with `the network is off in tests`.

Reasons never include a token, a password or a message body.
'''


def main() -> None:
    for mod in MODULES:
        name = mod["name"]
        ops = ops_for(mod)
        module_rs = STDLIB / f"{name}.rs"
        module_rs.write_text(write_module_rs(mod, ops), encoding="utf-8")
        subprocess.check_call(["rustfmt", "--edition", "2021", str(module_rs)])
        (STDLIB / f"{name}_offline.rs.template").write_text(
            f'// Used by check and test. No code here can open a connection.\n'
            f'fn blasto_{name}_transport(_request: Blasto{pascal(name)}Request) -> Result<String, String> {{\n'
            f'    Err("the network is off in tests".into())\n'
            f'}}\n',
            encoding="utf-8",
        )
        if mod["kind"] == "imap":
            (STDLIB / f"{name}.rs.template").write_text(IMAP_RUNTIME, encoding="utf-8")
            (STDLIB / f"{name}_native.rs.template").write_text(IMAP_NATIVE, encoding="utf-8")
            (STDLIB / f"{name}.crates.template").write_text("", encoding="utf-8")
        elif mod["kind"] == "smtp":
            (STDLIB / f"{name}.rs.template").write_text(SMTP_RUNTIME, encoding="utf-8")
            (STDLIB / f"{name}_native.rs.template").write_text(SMTP_NATIVE, encoding="utf-8")
            (STDLIB / f"{name}.crates.template").write_text("", encoding="utf-8")
        else:
            runtime = fill(REST_RUNTIME, mod)
            if mod["kind"] == "email":
                runtime += email_functions(mod)
            else:
                runtime += rest_functions(mod, ops)
            (STDLIB / f"{name}.rs.template").write_text(runtime, encoding="utf-8")
            (STDLIB / f"{name}_native.rs.template").write_text(fill(NATIVE_REST, mod), encoding="utf-8")
            (STDLIB / f"{name}.crates.template").write_text(
                'reqwest = { version = "0.12", default-features = false, features = ["blocking", "rustls-tls"] }\n',
                encoding="utf-8",
            )
            (STDLIB / f"{name}_worker.rs.template").write_text(fill(WORKER_RS, mod), encoding="utf-8")
            (STDLIB / f"{name}_worker.mjs.template").write_text(fill(WORKER_JS, mod), encoding="utf-8")
            if name == "fastmail":
                native = (STDLIB / "fastmail_native.rs.template").read_text(encoding="utf-8")
                native = native.replace(
                    '    let url = format!("{}{}", blasto_fastmail_base(request.url_env)?, request.path);\n'
                    "    let client = blasto_fastmail_client().ok_or(\"could not start the HTTP client\")?;",
                    FASTMAIL_NATIVE_PREP,
                )
                native = native.replace(".body(request.body.clone());", ".body(body);")
                (STDLIB / "fastmail_native.rs.template").write_text(native, encoding="utf-8")
                worker = (STDLIB / "fastmail_worker.mjs.template").read_text(encoding="utf-8")
                worker = worker.replace(
                    "  if (body) headers['Content-Type'] = 'application/json'\n  try {\n    const response = await fetch(root + path, {\n      method,\n      headers,\n      body: body || undefined,",
                    FASTMAIL_WORKER_PREP,
                )
                (STDLIB / "fastmail_worker.mjs.template").write_text(worker, encoding="utf-8")
        (DOCS / f"{name}.md").write_text(write_docs(mod, ops), encoding="utf-8")
        print("wrote", name)
    subprocess.check_call(["rustfmt", "--edition", "2021", str(STDLIB / "mod.rs")])


if __name__ == "__main__":
    main()
