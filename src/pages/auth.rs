use garde::Validate;
use leptos::{html, prelude::*, reactive::spawn_local};
use leptos_router::components::A;

use crate::components::text_input::TextInput;
use crate::models::{
    api_responses::ApiResponse,
    auth::{LoginFormData, Platform, RegistrationFormData},
    user::Identifier,
};
use crate::server_functions::auth::{
    get_discord_oauth_url, get_google_oauth_url, get_microsoft_oauth_url, login, register,
};

fn finish_auth(
    result: Result<ApiResponse<String>, ServerFnError>,
    pending: RwSignal<bool>,
    set_error: WriteSignal<String>,
) {
    let message = match result {
        Ok(response) if response.data.is_some() && response.error.is_none() => {
            if window().location().set_href("/home").is_ok() {
                return;
            }
            "You're signed in. Open the home page to continue.".to_string()
        }
        Ok(response) => response
            .error
            .unwrap_or_else(|| "Authentication failed. Please try again.".to_string()),
        Err(_) => "Unable to complete the request. Please try again.".to_string(),
    };
    set_error.set(message);
    pending.set(false);
}

#[component]
pub fn Register() -> impl IntoView {
    let pending = RwSignal::new(false);
    let (ready, set_ready) = signal(false);
    Effect::new(move |_| set_ready.set(true));

    let (error, set_error) = signal("".to_string());
    let (name_error, set_name_error) = signal(String::new());
    let (password_error, set_password_error) = signal(String::new());
    let (identifier_error, set_identifier_error) = signal(String::new());

    let name_input: NodeRef<html::Input> = NodeRef::new();
    let email_or_mobile_input: NodeRef<html::Input> = NodeRef::new();
    let password_input: NodeRef<html::Input> = NodeRef::new();

    let start_google_login = move |_| {
        spawn_local(async move {
            match get_google_oauth_url().await {
                Ok(response) => {
                    if let Some(url) = response.data {
                        window().location().set_href(&url).ok();
                    }
                }
                Err(e) => {
                    set_error.set(format!("Failed to start Google login: {}", e));
                }
            }
        });
    };

    let start_discord_login = move |_| {
        spawn_local(async move {
            match get_discord_oauth_url().await {
                Ok(response) => {
                    if let Some(url) = response.data {
                        window().location().set_href(&url).ok();
                    }
                }
                Err(e) => {
                    set_error.set(format!("Failed to start Discord login: {}", e));
                }
            }
        });
    };

    let start_microsoft_login = move |_| {
        spawn_local(async move {
            match get_microsoft_oauth_url().await {
                Ok(response) => {
                    if let Some(url) = response.data {
                        window().location().set_href(&url).ok();
                    }
                }
                Err(e) => {
                    set_error.set(format!("Failed to start Microsoft login: {}", e));
                }
            }
        });
    };

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if !ready.get_untracked() || pending.get_untracked() {
            return;
        }

        set_name_error.set(String::new());
        set_identifier_error.set(String::new());
        set_password_error.set(String::new());
        set_error.set(String::new());

        let name_value = name_input.get().expect("<input> should be mounted").value();
        let email_or_mobile_value = email_or_mobile_input
            .get()
            .expect("<input> should be mounted")
            .value();
        let password_value = password_input
            .get()
            .expect("<input> should be mounted")
            .value();

        let identifier = if email_or_mobile_value.contains('@') {
            Identifier::Email(email_or_mobile_value)
        } else {
            Identifier::Mobile(email_or_mobile_value)
        };

        let registration_form = RegistrationFormData {
            name: name_value,
            identifier,
            password: password_value,
            platform: Platform::Web,
        };

        if let Err(report) = registration_form.validate() {
            for (field, error) in report.iter() {
                let field_str = field.to_string();
                let error_msg = error.to_string();

                if field_str.starts_with("name") {
                    set_name_error.set(error_msg);
                } else if field_str.starts_with("identifier") {
                    set_identifier_error.set(error_msg);
                } else if field_str.starts_with("password") {
                    set_password_error.set(error_msg);
                }
            }
            return;
        }

        pending.set(true);
        spawn_local(async move {
            finish_auth(register(registration_form).await, pending, set_error);
        });
    };

    view! {
        <div class="grid min-h-svh w-full min-w-0 bg-surface-900 px-4 py-6 sm:px-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)] lg:items-center lg:gap-8 lg:px-12 lg:py-10 xl:px-24">
            <section class="hidden min-w-0 content-center gap-10 lg:grid xl:gap-16">

                <div class = "flex gap-2">
                    <img class = "w-auto h-16 rounded-full" src = "/assets/logo.webp" />

                    <div class = "w-full min-w-0">
                        <img class = "w-auto h-12 max-w-full" src="/assets/logo-text.webp" alt="Merzah <logo>" />
                        <span class = "text-foreground-600">Your Mosque, Your Community</span>
                    </div>

                </div>

                <div class = "grid w-full max-w-xl gap-8 xl:gap-16">
                    <p class = "min-w-0 text-3xl font-bold text-foreground-900 text-balance break-words xl:text-4xl">
                        "Join us to connect with your mosque, stay informed on events, and grow in deen and dunya"
                    </p>

                    <p class = "text-foreground-600">
                        "Be part of a growing community: register today to access prayer times, community events, and Islamic and worldly knowledge."
                    </p>
                </div>

            </section>

            <section class = "bg-surface-700 static w-full max-w-md justify-self-center rounded-3xl px-6 py-8 text-foreground-900 sm:px-10 lg:justify-self-end lg:mr-8 xl:mr-16">

                <div class = "gap-2 mb-4 hidden min-w-0 max-[863px]:flex w-full">
                    <img class = "w-auto h-10 rounded-full" src = "/assets/logo.webp" />

                    <div class = "w-full min-w-0">
                        <img class = "w-auto h-6 max-w-full" src="/assets/logo-text.webp" alt="Merzah <logo>" />
                        <span class = "text-foreground-600 text-[0.85rem]">Your Mosque, Your Community</span>
                    </div>

                </div>

                <form method="post" on:submit = on_submit class = "grid gap-3 mb-2 w-full min-w-0">
                    <div class="min-w-0">
                        <h1 class = "text-2xl font-bold">Register</h1>
                        <h2 class = "text-foreground-400">Sign up to get started</h2>
                    </div>

                    <TextInput
                        label = "Full Name"
                        name = "name"
                        placeholder = "Armaan Ali"
                        input_type = "text"
                        node_ref = name_input
                        error_signal = name_error
                    />

                    <TextInput
                        label = "Email or Mobile"
                        name = "contact"
                        placeholder = "email@example.com or +91923XXXXX90"
                        input_type = "text"
                        node_ref = email_or_mobile_input
                        error_signal = identifier_error
                    />

                    <TextInput
                        label = "Password"
                        name = "password"
                        placeholder = "Create a password"
                        input_type = "password"
                        node_ref = password_input
                        error_signal = password_error
                        hint = "Password must contain 8 characters"
                    />

                    <button
                        class = "inline-flex min-h-[44px] items-center justify-center bg-indigo-400 hover:bg-indigo-500 transition-colors duration-300 cursor-pointer font-bold text-white py-2 rounded-2xl "
                        disabled=move || !ready.get() || pending.get()
                        aria-live="polite"
                        type = "submit">
                        {move || if pending.get() { "Creating account…" } else { "Create Account" }}
                    </button>

                </form>

                <div class="flex min-w-0 items-center gap-4 my-4 w-full">
                    <div class="flex-1 h-px bg-gray-300"></div>
                    <span class="shrink-0 text-[.8rem] text-foreground-600">Or continue with</span>
                    <div class="flex-1 h-px bg-gray-300"></div>
                </div>

                <div class="flex min-w-0 gap-2 mb-6 w-full">
                    <button
                        on:click = start_google_login
                        class = "min-h-[44px] flex-1 flex min-h-[44px] items-center justify-center gap-2 bg-surface-700 text-foreground-600 font-semibold py-2 px-2 rounded-2xl border border-stroke-muted hover:bg-surface-800 transition-colors"
                    >
                        <img src="https://www.google.com/favicon.ico" alt="Google" class="w-5 h-5" />
                    </button>

                    <button
                        on:click = start_discord_login
                        class = "min-h-[44px] flex-1 flex min-h-[44px] items-center justify-center gap-2 bg-[#5865F2] text-white font-semibold py-2 px-2 rounded-2xl border border-[#5865F2] hover:bg-[#4752C4] transition-colors"
                    >
                        <svg class="w-5 h-5 text-white" fill="currentColor" viewBox="0 0 24 24">
                            <path d="M20.317 4.37a19.791 19.791 0 0 0-4.885-1.515.074.074 0 0 0-.079.037c-.21.375-.444.864-.608 1.25a18.27 18.27 0 0 0-5.487 0 12.64 12.64 0 0 0-.617-1.25.077.077 0 0 0-.079-.037A19.736 19.736 0 0 0 3.677 4.37a.07.07 0 0 0-.032.027C.533 9.046-.32 13.58.099 18.057a.082.082 0 0 0 .031.057 19.9 19.9 0 0 0 5.993 3.03.078.078 0 0 0 .084-.028 14.09 14.09 0 0 0 1.226-1.994.076.076 0 0 0-.041-.106 13.107 13.107 0 0 1-1.872-.892.077.077 0 0 1-.008-.128 10.2 10.2 0 0 0 .372-.292.074.074 0 0 1 .077-.01c3.928 1.793 8.18 1.793 12.062 0a.074.074 0 0 1 .078.01c.12.098.246.198.373.292a.077.077 0 0 1-.006.127 12.299 12.299 0 0 1-1.873.892.077.077 0 0 0-.041.107c.36.698.772 1.362 1.225 1.993a.076.076 0 0 0 .084.028 19.839 19.839 0 0 0 6.002-3.03.077.077 0 0 0 .032-.054c.5-5.177-.838-9.674-3.549-13.66a.061.061 0 0 0-.031-.03zM8.02 15.33c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.956-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.956 2.418-2.157 2.418zm7.975 0c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.955-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.946 2.418-2.157 2.418z"/>
                        </svg>
                    </button>

                    <button
                        on:click = start_microsoft_login
                        class = "flex-1 flex min-h-[44px] items-center justify-center gap-2 bg-[#00A4EF] text-white font-semibold py-2 px-2 rounded-2xl border border-[#00A4EF] hover:bg-[#0088CC] transition-colors"
                    >
                        <svg class="w-5 h-5 text-white" viewBox="0 0 23 23">
                            <path fill="white" d="M1 1h10v10H1z"/>
                            <path fill="white" d="M1 12h10v10H1z"/>
                            <path fill="white" d="M12 1h10v10H12z"/>
                            <path fill="white" d="M12 12h10v10H12z"/>
                        </svg>
                    </button>
                </div>

                <p role="alert">{error}</p>

                <p class = "text-[0.90rem] text-foreground-600 text-center mb-2">"Already have an account?"</p>
                <A href = "/login" attr:class="block w-full min-w-0">
                    <button
                    class = "inline-flex min-h-[44px] w-full items-center justify-center bg-transparent border-indigo-400 border-2 hover:bg-indigo-300/30 transition-colors duration-300 cursor-pointer font-bold text-indigo-400 py-2 rounded-2xl"
                    type = "submit">Login
                    </button>
                </A>

            </section>

        </div>
    }
}

#[component]
pub fn Login() -> impl IntoView {
    let pending = RwSignal::new(false);
    let (ready, set_ready) = signal(false);
    Effect::new(move |_| set_ready.set(true));

    let (error, set_error) = signal("".to_string());
    let (identifier_error, set_identifier_error) = signal(String::new());
    let (password_error, set_password_error) = signal(String::new());

    let email_or_mobile_input: NodeRef<html::Input> = NodeRef::new();
    let password_input: NodeRef<html::Input> = NodeRef::new();

    let start_google_login = move |_| {
        spawn_local(async move {
            match get_google_oauth_url().await {
                Ok(response) => {
                    if let Some(url) = response.data {
                        window().location().set_href(&url).ok();
                    }
                }
                Err(e) => {
                    set_error.set(format!("Failed to start Google login: {}", e));
                }
            }
        });
    };

    let start_discord_login = move |_| {
        spawn_local(async move {
            match get_discord_oauth_url().await {
                Ok(response) => {
                    if let Some(url) = response.data {
                        window().location().set_href(&url).ok();
                    }
                }
                Err(e) => {
                    set_error.set(format!("Failed to start Discord login: {}", e));
                }
            }
        });
    };

    let start_microsoft_login = move |_| {
        spawn_local(async move {
            match get_microsoft_oauth_url().await {
                Ok(response) => {
                    if let Some(url) = response.data {
                        window().location().set_href(&url).ok();
                    }
                }
                Err(e) => {
                    set_error.set(format!("Failed to start Microsoft login: {}", e));
                }
            }
        });
    };

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if !ready.get_untracked() || pending.get_untracked() {
            return;
        }

        // Clear previous errors
        set_identifier_error.set(String::new());
        set_password_error.set(String::new());
        set_error.set(String::new());

        let email_or_mobile_value = email_or_mobile_input
            .get()
            .expect("failed to get the the email or mobile input node unfortunately")
            .value();

        let password_value = password_input
            .get()
            .expect("Failed to get the password input node unfortunately")
            .value();

        let is_mobile = email_or_mobile_value.chars().all(|c| {
            c.is_digit(10)
                || c == '+'
                || c.is_whitespace()
                || c == '-'
                || c == '.'
                || c == '('
                || c == ')'
        });

        let identifier = if is_mobile {
            Identifier::Mobile(email_or_mobile_value)
        } else {
            Identifier::Email(email_or_mobile_value)
        };
        let login_form = LoginFormData {
            identifier,
            password: password_value,
            platform: Platform::Web,
        };

        if let Err(report) = login_form.validate() {
            for (field, error) in report.iter() {
                let field_str = field.to_string();
                let error_msg = error.to_string();

                if field_str.starts_with("identifier") {
                    set_identifier_error
                        .set("A valid email or mobile number is required".to_string());
                } else if field_str.starts_with("password") {
                    set_password_error.set(error_msg);
                }
            }
            return;
        }

        pending.set(true);
        spawn_local(async move {
            finish_auth(login(login_form).await, pending, set_error);
        });
    };

    view! {
        <div class="grid min-h-svh w-full min-w-0 bg-surface-900 px-4 py-6 sm:px-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)] lg:items-center lg:gap-8 lg:px-12 lg:py-10 xl:px-24">
            <section class="hidden min-w-0 content-center gap-10 lg:grid xl:gap-16">

                <div class = "flex gap-2">
                    <img class = "w-auto h-16 rounded-full" src = "/assets/logo.webp" />

                    <div class = "w-full min-w-0">
                        <img class = "w-auto h-12 max-w-full" src="/assets/logo-text.webp" alt="Merzah <logo>" />
                        <span class = "text-foreground-600">Your Mosque, Your Community</span>
                    </div>

                </div>

                <div class = "grid w-full max-w-xl gap-8 xl:gap-16">
                    <p class = "min-w-0 text-3xl font-bold text-foreground-900 text-balance break-words xl:text-4xl">
                        "Welcome back to your mosques, stay informed on events, and grow in deen and dunya"
                    </p>

                    <p class = "text-foreground-600">
                        "Rooted in Islamic values: connecting Muslims with their masajid and empowering everyone through holistic, ethical learning."
                    </p>
                </div>

            </section>

            <section class = "bg-surface-700 static w-full max-w-md justify-self-center rounded-3xl px-6 py-8 text-foreground-900 sm:px-10 lg:justify-self-end lg:mr-8 xl:mr-16">

                <div class = "gap-2 mb-4 hidden max-[863px]:flex w-full min-w-0">
                    <img class = "w-auto h-10 rounded-full" src = "/assets/logo.webp" />

                    <div class = "w-full min-w-0">
                        <img class = "w-auto h-6 max-w-full" src="/assets/logo-text.webp" alt="Merzah <logo>" />
                        <span class = "text-foreground-600 text-[0.85rem]">Your Mosque, Your Community</span>
                    </div>

                </div>

                <form method="post" on:submit = on_submit class = "grid gap-4 mb-3 w-full min-w-0">
                    <div class="min-w-0">
                        <h1 class = "text-2xl font-bold">"Login"</h1>
                        <h2 class = "text-foreground-400">"Welcome back. please enter your details."</h2>
                    </div>

                    <TextInput
                        label = "Email or Mobile"
                        name = "contact"
                        placeholder = "email@example.com or +91923XXXXX90"
                        input_type = "text"
                        node_ref = email_or_mobile_input
                        error_signal = identifier_error
                    />

                    <div class="min-w-0">
                        <TextInput
                            label = "Password"
                            name = "password"
                            placeholder = "Enter your password"
                            input_type = "password"
                            node_ref = password_input
                            error_signal = password_error
                            hint = "Password must contain 8 characters"
                        />
                        <div>
                            <A href = "/forgot-password" attr:class = "inline-flex min-h-[44px] items-center text-indigo-400 font-bold">"Forgot password?"</A>
                        </div>
                    </div>

                    <button
                        class = "inline-flex min-h-[44px] items-center justify-center bg-indigo-400 hover:bg-indigo-500 transition-colors duration-300 cursor-pointer font-bold text-white py-2 rounded-2xl "
                        disabled=move || !ready.get() || pending.get()
                        aria-live="polite"
                        type = "submit">
                        {move || if pending.get() { "Logging in…" } else { "Login" }}
                    </button>


                </form>

                <div class="flex min-w-0 items-center gap-4 mb-6 mt-6 w-full">
                    <div class="flex-1 h-px bg-gray-300"></div>
                    <span class="shrink-0 text-[.8rem] text-foreground-600">Or continue with</span>
                    <div class="flex-1 h-px bg-gray-300"></div>
                </div>

                <div class="flex min-w-0 gap-2 mb-8 w-full">
                    <button
                        on:click = start_google_login
                        class = "flex-1 flex min-h-[44px] items-center justify-center gap-2 bg-surface-700 text-foreground-600 font-semibold py-2 px-2 rounded-2xl border border-stroke-muted hover:bg-surface-800 transition-colors"
                    >
                        <img src="https://www.google.com/favicon.ico" alt="Google" class="w-5 h-5" />
                    </button>

                    <button
                        on:click = start_discord_login
                        class = "flex-1 flex min-h-[44px] items-center justify-center gap-2 bg-[#5865F2] text-white font-semibold py-2 px-2 rounded-2xl border border-[#5865F2] hover:bg-[#4752C4] transition-colors"
                    >
                        <svg class="w-5 h-5 text-white" fill="currentColor" viewBox="0 0 24 24">
                            <path d="M20.317 4.37a19.791 19.791 0 0 0-4.885-1.515.074.074 0 0 0-.079.037c-.21.375-.444.864-.608 1.25a18.27 18.27 0 0 0-5.487 0 12.64 12.64 0 0 0-.617-1.25.077.077 0 0 0-.079-.037A19.736 19.736 0 0 0 3.677 4.37a.07.07 0 0 0-.032.027C.533 9.046-.32 13.58.099 18.057a.082.082 0 0 0 .031.057 19.9 19.9 0 0 0 5.993 3.03.078.078 0 0 0 .084-.028 14.09 14.09 0 0 0 1.226-1.994.076.076 0 0 0-.041-.106 13.107 13.107 0 0 1-1.872-.892.077.077 0 0 1-.008-.128 10.2 10.2 0 0 0 .372-.292.074.074 0 0 1 .077-.01c3.928 1.793 8.18 1.793 12.062 0a.074.074 0 0 1 .078.01c.12.098.246.198.373.292a.077.077 0 0 1-.006.127 12.299 12.299 0 0 1-1.873.892.077.077 0 0 0-.041.107c.36.698.772 1.362 1.225 1.993a.076.076 0 0 0 .084.028 19.839 19.839 0 0 0 6.002-3.03.077.077 0 0 0 .032-.054c.5-5.177-.838-9.674-3.549-13.66a.061.061 0 0 0-.031-.03zM8.02 15.33c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.956-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.956 2.418-2.157 2.418zm7.975 0c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.955-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.946 2.418-2.157 2.418z"/>
                        </svg>
                    </button>

                    <button
                        on:click = start_microsoft_login
                        class = "flex-1 flex min-h-[44px] items-center justify-center gap-2 bg-[#00A4EF] text-white font-semibold py-2 px-2 rounded-2xl border border-[#00A4EF] hover:bg-[#0088CC] transition-colors"
                    >
                        <svg class="w-5 h-5 text-white" viewBox="0 0 23 23">
                            <path fill="white" d="M1 1h10v10H1z"/>
                            <path fill="white" d="M1 12h10v10H1z"/>
                            <path fill="white" d="M12 1h10v10H12z"/>
                            <path fill="white" d="M12 12h10v10H12z"/>
                        </svg>
                    </button>
                </div>

                <p role="alert">{error}</p>

                <div class = "w-full min-w-0">
                    <p class = "text-[0.90rem] text-foreground-600 text-center mb-2">"Don't have an account?"</p>
                    <A href = "/register" attr:class="block w-full min-w-0">
                        <button
                        class = "inline-flex min-h-[44px] w-full items-center justify-center bg-transparent border-indigo-400 border-2 hover:bg-indigo-300/30 transition-colors duration-300 cursor-pointer font-bold text-indigo-400 py-2 rounded-2xl"
                        type = "submit">Register
                        </button>
                    </A>
                </div>

            </section>

        </div>
    }
}
