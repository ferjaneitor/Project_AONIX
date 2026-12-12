//! The two GPU programs of the viewer, built as `naga`'s intermediate form
//! instead of written in a shader language: the project is Rust only.
//!
//! Vertex: `clip = position * camera.xy + camera.zw`, the colour passed on.
//! Fragment: that colour.

use wgpu::naga::{
    AddressSpace, BinaryOperator, Binding, Block, BuiltIn, EntryPoint, Expression, Function,
    FunctionArgument, FunctionResult, GlobalVariable, Handle, Interpolation, Literal, Module,
    ResourceBinding, Sampling, Scalar, ShaderStage, Span, Statement, StructMember,
    SwizzleComponent, Type, TypeInner, VectorSize,
};

fn declare(module: &mut Module, inner: TypeInner) -> Handle<Type> {
    module
        .types
        .insert(Type { name: None, inner }, Span::UNDEFINED)
}

fn push(function: &mut Function, expression: Expression) -> Handle<Expression> {
    function.expressions.append(expression, Span::UNDEFINED)
}

/// Vertex attribute or fragment target: no interpolation.
fn slot(location: u32) -> Binding {
    Binding::Location {
        location,
        interpolation: None,
        sampling: None,
        blend_src: None,
        per_primitive: false,
    }
}

/// The colour as it travels from one stage to the other.
fn carried() -> Binding {
    Binding::Location {
        location: 0,
        interpolation: Some(Interpolation::Perspective),
        sampling: Some(Sampling::Center),
        blend_src: None,
        per_primitive: false,
    }
}

fn argument(ty: Handle<Type>, binding: Binding) -> FunctionArgument {
    FunctionArgument {
        name: None,
        ty,
        binding: Some(binding),
    }
}

fn entry(name: &str, stage: ShaderStage, function: Function) -> EntryPoint {
    EntryPoint {
        name: name.to_string(),
        stage,
        early_depth_test: None,
        workgroup_size: [0; 3],
        workgroup_size_overrides: None,
        function,
        mesh_info: None,
        task_payload: None,
        incoming_ray_payload: None,
    }
}

pub fn module() -> Module {
    let mut module = Module::default();
    let vector = |size| TypeInner::Vector {
        size,
        scalar: Scalar::F32,
    };
    let two = declare(&mut module, vector(VectorSize::Bi));
    let four = declare(&mut module, vector(VectorSize::Quad));
    let member = |binding, offset| StructMember {
        name: None,
        ty: four,
        binding: Some(binding),
        offset,
    };
    let position = Binding::BuiltIn(BuiltIn::Position { invariant: false });
    let out = declare(
        &mut module,
        TypeInner::Struct {
            members: vec![member(position, 0), member(carried(), 16)],
            span: 32,
        },
    );
    let camera = module.global_variables.append(
        GlobalVariable {
            name: None,
            space: AddressSpace::Uniform,
            binding: Some(ResourceBinding {
                group: 0,
                binding: 0,
            }),
            ty: four,
            init: None,
            memory_decorations: Default::default(),
        },
        Span::UNDEFINED,
    );

    let mut vertex = Function {
        arguments: vec![argument(two, slot(0)), argument(four, slot(1))],
        result: Some(FunctionResult {
            ty: out,
            binding: None,
        }),
        ..Function::default()
    };
    // Arguments, globals and literals exist from the start; the rest is
    // computed by the `Emit` below, which takes one unbroken range.
    let point = push(&mut vertex, Expression::FunctionArgument(0));
    let color = push(&mut vertex, Expression::FunctionArgument(1));
    let pointer = push(&mut vertex, Expression::GlobalVariable(camera));
    let zero = push(&mut vertex, Expression::Literal(Literal::F32(0.0)));
    let one = push(&mut vertex, Expression::Literal(Literal::F32(1.0)));
    let before = vertex.expressions.len();
    let loaded = push(&mut vertex, Expression::Load { pointer });
    let half = |vertex: &mut Function, pattern| {
        let part = Expression::Swizzle {
            size: VectorSize::Bi,
            vector: loaded,
            pattern,
        };
        push(vertex, part)
    };
    use SwizzleComponent::{W, X, Y, Z};
    let scale = half(&mut vertex, [X, Y, Z, W]);
    let offset = half(&mut vertex, [Z, W, X, Y]);
    let binary = |op, left, right| Expression::Binary { op, left, right };
    let scaled = push(&mut vertex, binary(BinaryOperator::Multiply, point, scale));
    let moved = push(&mut vertex, binary(BinaryOperator::Add, scaled, offset));
    let clip = push(
        &mut vertex,
        Expression::Compose {
            ty: four,
            components: vec![moved, zero, one],
        },
    );
    let result = push(
        &mut vertex,
        Expression::Compose {
            ty: out,
            components: vec![clip, color],
        },
    );
    vertex.body = Block::from_vec(vec![
        Statement::Emit(vertex.expressions.range_from(before)),
        Statement::Return {
            value: Some(result),
        },
    ]);

    let mut fragment = Function {
        arguments: vec![argument(four, carried())],
        result: Some(FunctionResult {
            ty: four,
            binding: Some(slot(0)),
        }),
        ..Function::default()
    };
    let color = push(&mut fragment, Expression::FunctionArgument(0));
    fragment.body = Block::from_vec(vec![Statement::Return { value: Some(color) }]);

    module.entry_points = vec![
        entry("vertex", ShaderStage::Vertex, vertex),
        entry("fragment", ShaderStage::Fragment, fragment),
    ];
    module
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::naga::ShaderStage;
    use wgpu::naga::valid::{Capabilities, ValidationFlags, Validator};

    /// Without a GPU: what `wgpu` would refuse when the window opens.
    #[test]
    fn the_shader_is_valid_and_has_both_stages() {
        let module = module();
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap();
        let stages: Vec<(&str, ShaderStage)> = module
            .entry_points
            .iter()
            .map(|entry| (entry.name.as_str(), entry.stage))
            .collect();
        assert_eq!(
            stages,
            [
                ("vertex", ShaderStage::Vertex),
                ("fragment", ShaderStage::Fragment)
            ]
        );
    }
}
