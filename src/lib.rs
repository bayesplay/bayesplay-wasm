use bayesplay::prelude::*;
use interface::{LikelihoodInterface, PlannedRates, PriorInterface, RobustnessInterface, SequentialPlanningOutput};
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct PlotPoint {
    x: Option<f64>,
    y: Option<f64>,
}

#[derive(Serialize)]
struct MultiPoint {
    x: Option<f64>,
    posterior: Option<f64>,
    likelihood: Option<f64>,
    prior: Option<f64>,
}

#[wasm_bindgen]
pub fn prior_plot(prior: &JsValue, x_values: &[f64]) -> Result<JsValue, JsError> {
    let prior = convert_prior_interface(prior)?;

    let y_values = prior.function(x_values)?;
    let array = x_values
        .iter()
        .zip(y_values)
        .map(|(x, y)| {
            let x = Some(*x);
            PlotPoint { x, y }
        })
        .collect::<Vec<PlotPoint>>();

    serde_wasm_bindgen::to_value(&array)
        .map_err(|e| JsError::new(&format!("Failed to serialize output: {e}")))
}

#[wasm_bindgen]
pub fn likelihood_plot(likelihood: &JsValue, x_values: &[f64]) -> Result<JsValue, JsError> {
    let likelihood = convert_likelihood_interface(likelihood)?;

    let y_values = likelihood.function(x_values)?;
    let array = x_values
        .iter()
        .zip(y_values)
        .map(|(x, y)| {
            let x = Some(*x);
            PlotPoint { x, y }
        })
        .collect::<Vec<PlotPoint>>();

    serde_wasm_bindgen::to_value(&array)
        .map_err(|e| JsError::new(&format!("Failed to serialize output: {e}")))
}

#[wasm_bindgen]
/// Evaluate the prior predictive density at possible observations.
///
/// Integrates the sampling density over the supplied prior. The likelihood's
/// observation is replaced by each x value; its other parameters are retained.
/// Returns { x, y } points, with undefined y for failed evaluations.
pub fn predictive_plot(
    likelihood: &JsValue,
    prior: &JsValue,
    x_values: &[f64],
) -> Result<JsValue, JsError> {
    let likelihood = convert_likelihood_interface(likelihood)?;
    let prior = convert_prior_interface(prior)?;
    let predictive = (likelihood * prior).predictive();
    let y_values = predictive.function(x_values)?;
    let points = x_values
        .iter()
        .zip(y_values)
        .map(|(&x, y)| PlotPoint { x: Some(x), y })
        .collect::<Vec<_>>();
    serde_wasm_bindgen::to_value(&points)
        .map_err(|e| JsError::new(&format!("Failed to serialize output: {e}")))
}

#[wasm_bindgen]
pub fn multi_plot(
    likelihood: &JsValue,
    prior: &JsValue,
    x_values: &[f64],
) -> Result<JsValue, JsError> {
    let likelihood = convert_likelihood_interface(likelihood)?;
    let prior = convert_prior_interface(prior)?;

    let model = likelihood * prior;
    let posterior = model.posterior()?;

    // TODO: posterior function should return an specific error
    let posterior_y = posterior
        .function(x_values)
        .map_err(|e| JsError::new(&format!("Failed to compute posterior function: {e}")))?;

    let likelihood_y = likelihood.function(x_values)?;
    let prior_y = prior.function(x_values)?;

    let mut output: Vec<MultiPoint> = Vec::with_capacity(x_values.len());
    for i in 0..x_values.len() {
        let x = Some(x_values[i]);
        let posterior = posterior_y[i];
        let likelihood = likelihood_y[i];
        let prior = prior_y[i];
        output.push(MultiPoint {
            x,
            posterior,
            likelihood,
            prior,
        });
    }
    let output = serde_wasm_bindgen::to_value(&output)
        .map_err(|e| JsError::new(&format!("Failed to serialize output: {e}")))?;
    Ok(output)
}

#[wasm_bindgen]
pub fn bayesfactor(
    likelihood: &JsValue,
    alternative_prior: &JsValue,
    null_prior: &JsValue,
) -> Result<f64, JsError> {
    let likelihood = convert_likelihood_interface(likelihood)?;

    let null_prior = convert_prior_interface(null_prior)?;
    let alternative_prior = convert_prior_interface(alternative_prior)?;

    let m1 = likelihood * alternative_prior;
    let m0 = likelihood * null_prior;
    let bf = m1.integral()? / m0.integral()?;
    Ok(bf)
}

fn convert_prior_interface(prior: &JsValue) -> Result<Prior, JsError> {
    let prior_interface: PriorInterface = serde_wasm_bindgen::from_value(prior.clone())
        .map_err(|e| JsError::new(&format!("Failed to parse prior: {e}")))?;

    let prior: Prior = prior_interface
        .try_into()
        .map_err(|e| JsError::new(&format!("Failed to convert to prior: {e}")))?;
    Ok(prior)
}
fn convert_likelihood_interface(likelihood: &JsValue) -> Result<Likelihood, JsError> {
    let likelihood_interface: LikelihoodInterface =
        serde_wasm_bindgen::from_value(likelihood.clone())
            .map_err(|e| JsError::new(&format!("Failed to parse likelihood: {e}")))?;

    let likelihood: Likelihood = likelihood_interface
        .try_into()
        .map_err(|e| JsError::new(&format!("Failed to convert to Likelihood: {e}")))?;
    Ok(likelihood)
}

#[wasm_bindgen]
pub fn bayesfactor_batch(
    likelihood: &JsValue,
    alternative_priors: Vec<JsValue>,
    null_prior: &JsValue,
) -> Result<JsValue, JsError> {
    let likelihood = convert_likelihood_interface(likelihood)?;
    let null_prior = convert_prior_interface(null_prior)?;
    let alt_priors = alternative_priors
        .iter()
        .map(|x| convert_prior_interface(x).ok())
        .collect::<Vec<Option<Prior>>>();
    let result = bayesfactors(likelihood, &alt_priors, null_prior)
        .map_err(|e| JsError::new(&e.to_string()))?;
    serde_wasm_bindgen::to_value(&result)
        .map_err(|e| JsError::new(&format!("Failed to serialize output: {e}")))
}

/// Evaluate a robustness sweep or grid, varying one or two prior parameters.
#[wasm_bindgen]
pub fn robustness_batch(request: JsValue) -> Result<JsValue, JsError> {
    let request: RobustnessInterface = serde_wasm_bindgen::from_value(request)
        .map_err(|error| JsError::new(&format!("Failed to parse robustness request: {error}")))?;
    let output =
        interface::robustness(request).map_err(|error| JsError::new(&error.to_string()))?;
    output
        .serialize(&serde_wasm_bindgen::Serializer::new().serialize_missing_as_null(true))
        .map_err(|error| JsError::new(&format!("Failed to serialize robustness output: {error}")))
}

/// Evaluate fixed-sample evidence rates in design order.
#[wasm_bindgen]
pub fn fixed_planning(request: JsValue) -> Result<JsValue, JsError> {
    let request = serde_wasm_bindgen::from_value(request).map_err(|error| {
        JsError::new(&format!("Failed to parse fixed planning request: {error}"))
    })?;
    let output: Vec<Option<PlannedRates>> =
        interface::fixed_planning(request).map_err(|error| JsError::new(&error.to_string()))?;
    output
        .serialize(&serde_wasm_bindgen::Serializer::new().serialize_missing_as_null(true))
        .map_err(|error| {
            JsError::new(&format!(
                "Failed to serialize fixed planning output: {error}"
            ))
        })
}

/// Simulate one fixed-effect sequential batch with early stopping.
#[wasm_bindgen]
pub fn sequential_planning(request: JsValue) -> Result<JsValue, JsError> {
    let request = serde_wasm_bindgen::from_value(request).map_err(|error| {
        JsError::new(&format!(
            "Failed to parse sequential planning request: {error}"
        ))
    })?;
    let output: Option<SequentialPlanningOutput> = interface::sequential_planning(request)
        .map_err(|error| JsError::new(&error.to_string()))?;
    output
        .serialize(&serde_wasm_bindgen::Serializer::new().serialize_missing_as_null(true))
        .map_err(|error| {
            JsError::new(&format!(
                "Failed to serialize sequential planning output: {error}"
            ))
        })
}
