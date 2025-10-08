use hmac::{Hmac, Mac};
use sha2::Sha512;
use url::form_urlencoded;

type HmacSha512 = Hmac<Sha512>;

pub struct PaymentRequest<'a> {
    pub pid: &'a str,
    pub md: &'a str,
    pub prn: &'a str,
    pub amt: &'a str,
    pub crn: &'a str,
    pub dt: &'a str,
    pub r1: &'a str,
    pub r2: &'a str,
    pub ru: &'a str,
    pub secret_key: &'a str,
}

impl<'a> PaymentRequest<'a> {
    pub fn generate_dv(&self) -> String {
        // FonePay uses comma-separated string for signature generation
        let data = format!("{},{},{},{},{},{},{},{},{}", 
            self.pid, self.md, self.prn, self.amt, self.crn, self.dt, self.r1, self.r2, self.ru
        );
        
        let mut mac = HmacSha512::new_from_slice(self.secret_key.as_bytes()).unwrap();
        mac.update(data.as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }

    pub fn generate_url(&self, base_url: &str) -> String {
        let dv = self.generate_dv();
        
        // FonePay expects specific parameter order
        let query = form_urlencoded::Serializer::new(String::new())
            .append_pair("PID", self.pid)
            .append_pair("MD", self.md)
            .append_pair("PRN", self.prn)
            .append_pair("AMT", self.amt)
            .append_pair("CRN", self.crn)
            .append_pair("DT", self.dt)
            .append_pair("R1", self.r1)
            .append_pair("R2", self.r2)
            .append_pair("RU", self.ru)
            .append_pair("DV", &dv)
            .finish();

        format!("{}?{}", base_url, query)
    }

    // New method to generate HTML form for POST submission
    pub fn generate_html_form(&self, base_url: &str) -> String {
        let dv = self.generate_dv();
        
        format!(r#"<!DOCTYPE html>
<html>
<head>
    <title>FonePay Payment Redirect</title>
</head>
<body>
    <form id="fonepayForm" action="{}" method="POST">
        <input type="hidden" name="PID" value="{}">
        <input type="hidden" name="MD" value="{}">
        <input type="hidden" name="PRN" value="{}">
        <input type="hidden" name="AMT" value="{}">
        <input type="hidden" name="CRN" value="{}">
        <input type="hidden" name="DT" value="{}">
        <input type="hidden" name="R1" value="{}">
        <input type="hidden" name="R2" value="{}">
        <input type="hidden" name="RU" value="{}">
        <input type="hidden" name="DV" value="{}">
        <p>Redirecting to FonePay...</p>
        <button type="submit">Click here if not redirected automatically</button>
    </form>
    <script>
        document.getElementById('fonepayForm').submit();
    </script>
</body>
</html>"#, 
            base_url, self.pid, self.md, self.prn, self.amt, self.crn, 
            self.dt, self.r1, self.r2, self.ru, dv)
    }
}

pub fn verify_response(
    pid: &str,
    md: &str,
    prn: &str,
    amt: &str,
    crn: &str,
    dt: &str,
    r1: &str,
    r2: &str,
    ru: &str,
    received_dv: &str,
    secret_key: &str,
) -> bool {
    let data = format!("{},{},{},{},{},{},{},{},{}", pid, md, prn, amt, crn, dt, r1, r2, ru);
    let mut mac = HmacSha512::new_from_slice(secret_key.as_bytes()).unwrap();
    mac.update(data.as_bytes());
    let expected_dv = hex::encode(mac.finalize().into_bytes());

    expected_dv == received_dv
}